//! Live tests against a SQL Server as `sa`. The server is named entirely by the environment: run
//! with `MSSQL_TEST_HOST=<host> MSSQL_TEST_PORT=<port> MSSQL_TEST_PASSWORD=<pw>` in front of
//! `cargo test --test live -- --ignored`.

use std::io::{ErrorKind, Read, Write};
use std::net::{Shutdown, TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::mpsc::RecvTimeoutError;
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use osprey::conn::config::ConnConfig;
use osprey::db::catalog::{CatalogObject, DbObject, Item, MatchIn, Node, ObjectKind, TableDetails};
use osprey::db::count::spawn as count_rows;
use osprey::db::protocol::{Command, Event};
use osprey::db::worker::{WorkerHandle, spawn};
use osprey::diag;
use osprey::engine::Kind;
use osprey::model::result::{ColumnMeta, ResultSet};
use osprey::sql::count::count_query;
use osprey::sql::script_as::{ScriptAs, ScriptSubject, script};
use osprey::sql::slow::{TableFacts, slow_reason};
use osprey::sql::table_query::{Filter, TableQuery};
use osprey::store::settings::DEFAULT_SLOW_ROWS;

/// How long the server may take for one query, and how long it is given to stay silent.
const QUERY_WITHIN: Duration = Duration::from_secs(30);
const SILENCE: Duration = Duration::from_millis(500);
/// How a command that lost its connection ends its message; it reopens on the next command, never
/// inside this one.
const LOST: &str = "the connection was lost, reconnecting on the next run";
/// What a health poll says while the connection waits to be reopened by the next run.
const HEALTH_LOST: &str = "the connection was lost";
/// How long the 40-second query is given: past tiberius's 30-second default, with room to finish.
const LONG_QUERY_WITHIN: Duration = Duration::from_secs(60);
/// A whole TDS packet, header only, of a packet type no server sends: the driver can only fail to
/// read it. Its length (bytes 2-3) says it is complete, so the driver does not wait for more.
const BROKEN_HEADER: [u8; 8] = [0xFF, 0x01, 0x00, 0x08, 0x00, 0x00, 0x01, 0x00];
/// How long a cancel may take to reach a query and its connection to reopen.
const CANCEL_WITHIN: Duration = Duration::from_secs(2);
/// How long a test waits before it sets the cancel flag: the worker clears that flag when it starts an
/// `Execute`, so a flag set before the DB thread got into the query is wiped by that clear.
const STARTED: Duration = Duration::from_millis(250);
/// The login the failed-reconnect test disconnects from the server while its query runs.
const CANCEL_DISCONNECT_LOGIN: &str = "osprey_live_cancel_disconnect";
/// The login without `VIEW DATABASE STATE` that reads the details of a table.
const DETAILS_LOGIN: &str = "osprey_live_details";
/// The login the reconnect test shuts out of the database its query ran in.
const CANCEL_CONTEXT_LOGIN: &str = "osprey_live_cancel_context";
/// The login the count tests open their own connection with, so the sessions they look for on the
/// server are exactly the count's.
const COUNT_LOGIN: &str = "osprey_live_count";
/// A count the server sits on for half a minute: far past the second a cancel is given, so a
/// session that goes early went because the count was stopped, not because it finished.
const SLOW_COUNT: &str =
    "WAITFOR DELAY '00:00:30'; SELECT COUNT_BIG(*) FROM (SELECT 1 AS one) AS q";
/// What `db::count` answers for a count the link cancelled.
const COUNT_CANCELLED: &str = "the count was cancelled";
/// How long a cancelled count may take to end its thread and close its connection.
const COUNT_GONE_WITHIN: Duration = Duration::from_secs(1);
/// How long the server is given to come to the same number of sessions a test expects for a login.
const SESSIONS_WITHIN: Duration = Duration::from_secs(5);
const SESSIONS_PAUSE: Duration = Duration::from_millis(200);
/// The chunk size the worker batches at, `CHUNK_ROWS` in `db::worker`.
const CHUNK_ROWS: usize = 2_000;
/// The database the explorer tests walk: created by the test that needs it, on a server that has
/// not seen this app before.
const LIVE_DATABASE: &str = "osprey_live";
/// A database no server has: the catalog of it can only fail.
const MISSING_DATABASE: &str = "osprey_live_no_such_database";
/// One test at a time prepares [`LIVE_DATABASE`]: the tests run in parallel against one server, and
/// two of them finding it missing leaves the other to fail on it already being there.
static LIVE_SETUP: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// The password these tests log in with; a scratch login is created with the same one.
fn live_password() -> String {
    std::env::var("MSSQL_TEST_PASSWORD").unwrap_or_else(|_| {
        panic!("MSSQL_TEST_PASSWORD names the password these tests log in with")
    })
}

/// The server every test here runs against, named by the environment so that a test can never hand
/// its login to whatever happens to listen on a default port.
fn live_server() -> ConnConfig {
    let host = std::env::var("MSSQL_TEST_HOST").ok();
    let port = std::env::var("MSSQL_TEST_PORT")
        .ok()
        .and_then(|port| port.parse::<u16>().ok());

    match (host, port) {
        (Some(host), Some(port)) => ConnConfig {
            host,
            port,
            user: "sa".to_owned(),
            password: live_password(),
            trust_cert: true,
            ..ConnConfig::default()
        },
        _ => panic!(
            "MSSQL_TEST_HOST, MSSQL_TEST_PORT and MSSQL_TEST_PASSWORD together name the server \
             these tests run against"
        ),
    }
}

/// `value` as a SQL string literal, so a password with a quote in it stays one value.
fn sql_literal(value: &str) -> String {
    format!("'{}'", value.replace('\'', "''"))
}

/// A DB thread with a live connection.
fn connected_worker() -> WorkerHandle {
    connected(live_server())
}

/// A DB thread with a live connection that the app keeps read-only.
fn read_only_worker() -> WorkerHandle {
    let mut config = live_server();
    config.read_only = true;
    connected(config)
}

/// A DB thread connected with `config`, past the `Connected` and the `ContextChanged` that follows it.
fn connected(config: ConnConfig) -> WorkerHandle {
    let worker = connect(config);
    skip_context(&worker);
    worker
}

/// Consumes the `ContextChanged` every connect answers with.
fn skip_context(worker: &WorkerHandle) {
    let event = worker.events.recv_timeout(QUERY_WITHIN).unwrap();
    assert!(
        matches!(event, Event::ContextChanged(key) if !key.database.is_empty()),
        "the worker names the database queries run in, right after Connected"
    );
}

/// A DB thread told to connect with `config`, with only its `Connected` event consumed.
fn connect(config: ConnConfig) -> WorkerHandle {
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

/// Sends one `UseDatabase` and returns the event that answers it.
fn use_database(worker: &WorkerHandle, database: &str) -> Event {
    worker
        .commands
        .send(Command::UseDatabase(database.to_owned()))
        .unwrap();
    worker.events.recv_timeout(QUERY_WITHIN).unwrap()
}

/// Sends one `Explore` and returns the event that answers it.
fn explore(worker: &WorkerHandle, request_id: u64, node: &Node) -> Event {
    worker
        .commands
        .send(Command::Explore {
            request_id,
            node: node.clone(),
        })
        .unwrap();
    worker.events.recv_timeout(QUERY_WITHIN).unwrap()
}

/// The children an `Explored` carries, checked to answer the request and the node it was asked for:
/// the UI drops an answer of another request and files the rest under the node it carries.
fn children_of<'a>(event: &'a Event, request_id: u64, node: &Node) -> &'a [Item] {
    match event {
        Event::Explored {
            request_id: id,
            node: answered,
            items,
        } => {
            assert_eq!(*id, request_id, "answered under another request id");
            assert_eq!(answered, node, "answered under another node");
            items
        }
        other => panic!("expected Explored, got {other:?}"),
    }
}

/// The objects a `Contents` answer carries, checked to answer the request and the database it was
/// asked for: the UI files them under the node that asked, and an answer of another database would
/// list one server's tables under another's.
fn contents_of<'a>(event: &'a Event, request_id: u64, node: &Node) -> &'a [DbObject] {
    match event {
        Event::Contents {
            request_id: id,
            database,
            objects,
        } => {
            assert_eq!(*id, request_id, "answered under another request id");
            let Node::Contents { database: asked } = node else {
                panic!("contents answered a node that did not ask for contents");
            };
            assert_eq!(database, asked, "answered for another database");
            objects
        }
        other => panic!("expected Contents, got {other:?}"),
    }
}

/// The names of those children, in the order the server listed them.
fn names_of<'a>(event: &'a Event, request_id: u64, node: &Node) -> Vec<&'a str> {
    children_of(event, request_id, node)
        .iter()
        .map(|item| item.name.as_str())
        .collect()
}

/// Sends one `Definition` and returns the event that answers it.
fn definition(
    worker: &WorkerHandle,
    request_id: u64,
    database: &str,
    schema: &str,
    object: &str,
) -> Event {
    worker
        .commands
        .send(Command::Definition {
            request_id,
            database: database.to_owned(),
            schema: schema.to_owned(),
            object: object.to_owned(),
        })
        .unwrap();
    worker.events.recv_timeout(QUERY_WITHIN).unwrap()
}

/// Sends one `TableDetails` and returns what answers it, checked to answer the request it was asked
/// under: the tab files an answer under the request id it waits for.
fn table_details(
    worker: &WorkerHandle,
    request_id: u64,
    database: &str,
    schema: &str,
    table: &str,
) -> Result<TableDetails, String> {
    worker
        .commands
        .send(Command::TableDetails {
            request_id,
            database: database.to_owned(),
            schema: schema.to_owned(),
            table: table.to_owned(),
        })
        .unwrap();
    match worker.events.recv_timeout(QUERY_WITHIN).unwrap() {
        Event::TableDetails {
            request_id: id,
            details,
        } => {
            assert_eq!(id, request_id, "answered under another request id");
            Ok(*details)
        }
        Event::TableDetailsFailed {
            request_id: id,
            message,
        } => {
            assert_eq!(id, request_id, "failed under another request id");
            Err(message)
        }
        other => panic!("expected TableDetails, got {other:?}"),
    }
}

/// The source a `Definition` carries, checked to answer the request it was asked under: the pane
/// shows the text of the object it asked for and drops an answer of another request.
fn definition_text(event: &Event, request_id: u64) -> &str {
    match event {
        Event::Definition {
            request_id: id,
            text,
        } => {
            assert_eq!(*id, request_id, "answered under another request id");
            text
        }
        other => panic!("expected Definition, got {other:?}"),
    }
}

/// Sends one `LoadCatalog` and returns the event that answers it.
fn load_catalog(worker: &WorkerHandle, database: &str) -> Event {
    worker
        .commands
        .send(Command::LoadCatalog {
            database: database.to_owned(),
        })
        .unwrap();
    worker.events.recv_timeout(QUERY_WITHIN).unwrap()
}

/// The objects a `Catalog` carries, checked to be the catalog of the database it was asked for: the
/// UI keeps one catalog per database and files an answer of another one under the wrong name.
fn objects_of<'a>(event: &'a Event, database: &str) -> &'a [CatalogObject] {
    match event {
        Event::Catalog {
            database: loaded,
            objects,
        } => {
            assert_eq!(loaded, database, "answered for another database");
            objects
        }
        other => panic!("expected Catalog, got {other:?}"),
    }
}

/// The kind and the column names of `[schema].[name]` in a catalog, `None` when the catalog does not
/// hold that object.
fn object_of<'a>(
    objects: &'a [CatalogObject],
    schema: &str,
    name: &str,
) -> Option<(ObjectKind, Vec<&'a str>)> {
    objects
        .iter()
        .find(|object| object.schema == schema && object.name == name)
        .map(|object| {
            (
                object.kind,
                object
                    .columns
                    .iter()
                    .map(|column| column.name.as_str())
                    .collect(),
            )
        })
}

/// Creates [`LIVE_DATABASE`] and its table `dbo.t` where they are missing, on a connection that may
/// write, and moves that connection into it.
fn create_live_database(worker: &WorkerHandle) {
    let _setup = LIVE_SETUP
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());

    let events = run_query(
        worker,
        &format!(
            "IF DB_ID('{LIVE_DATABASE}') IS NULL \
             BEGIN EXEC('CREATE DATABASE {LIVE_DATABASE}') END"
        ),
    );
    assert!(
        matches!(events.last(), Some(Event::QueryDone { .. })),
        "{LIVE_DATABASE} could not be created: {events:?}"
    );

    assert!(
        matches!(use_database(worker, LIVE_DATABASE), Event::ContextChanged(key)
            if key.database == LIVE_DATABASE),
        "the connection did not move into {LIVE_DATABASE}"
    );

    let events = run_query(
        worker,
        "IF OBJECT_ID('dbo.t') IS NULL \
         BEGIN CREATE TABLE dbo.t (id int not null, name nvarchar(50) null) END",
    );
    assert!(
        matches!(events.last(), Some(Event::QueryDone { .. })),
        "{LIVE_DATABASE}.dbo.t could not be created: {events:?}"
    );
}

/// The database the slow query guard is checked against: one table of two million rows whose only
/// index is the primary key on `id`, so a sort on `note` is the read the guard asks about.
const GUARD_DATABASE: &str = "guard";
/// Rows of [`GUARD_DATABASE`].dbo.big: over the guard's default threshold, so the count it compares
/// with that threshold is what makes it ask.
const GUARD_ROWS: u64 = 2_000_000;

/// Creates [`GUARD_DATABASE`] and its `dbo.big` with [`GUARD_ROWS`] rows where they are missing. The
/// rows double themselves out of one another, which is the one way to reach two million of them in the
/// time one query is given, and the last statement cuts the doubling back to the number named: both
/// are no-ops once the table holds it, so a second run of the suite does not pay for the rows again.
fn create_guard_database(worker: &WorkerHandle) {
    let _setup = LIVE_SETUP
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());

    let created = run_query(
        worker,
        &format!(
            "IF DB_ID('{GUARD_DATABASE}') IS NULL \
             BEGIN EXEC('CREATE DATABASE {GUARD_DATABASE}') END"
        ),
    );
    assert!(
        matches!(created.last(), Some(Event::QueryDone { .. })),
        "{GUARD_DATABASE} could not be created: {created:?}"
    );
    // the table and its rows are made in that database: on a connection still in master, `dbo.big`
    // would be built there and the guard would read an empty table.
    assert!(
        matches!(use_database(worker, GUARD_DATABASE), Event::ContextChanged(key)
            if key.database == GUARD_DATABASE),
        "the connection did not move into {GUARD_DATABASE}"
    );

    for sql in [
        "IF OBJECT_ID('dbo.big') IS NULL BEGIN CREATE TABLE dbo.big \
         (id bigint not null, note nvarchar(40) not null, \
          CONSTRAINT pk_big PRIMARY KEY (id)) END",
        &format!(
            "DECLARE @n bigint = (SELECT COUNT_BIG(*) FROM dbo.big); \
             IF @n = 0 BEGIN INSERT INTO dbo.big (id, note) VALUES (1, 'row 1'); SET @n = 1 END; \
             WHILE @n < {GUARD_ROWS} BEGIN \
             INSERT INTO dbo.big (id, note) SELECT id + @n, CONCAT('row ', id + @n) FROM dbo.big; \
             SET @n = @n * 2 END"
        ),
        "IF OBJECT_ID('dbo.shaped') IS NULL BEGIN CREATE TABLE dbo.shaped (a bigint not null, b bigint not null, c bigint not null); CREATE INDEX ix_shaped_a ON dbo.shaped (a); CREATE INDEX ix_shaped_b ON dbo.shaped (b); ALTER INDEX ix_shaped_b ON dbo.shaped DISABLE; CREATE INDEX ix_shaped_c ON dbo.shaped (c) WHERE c > 0 END",
        "IF OBJECT_ID('dbo.stored') IS NULL BEGIN CREATE TABLE dbo.stored (a bigint not null, b bigint not null); CREATE CLUSTERED COLUMNSTORE INDEX cs_stored ON dbo.stored END",
        &format!(
            "IF (SELECT COUNT_BIG(*) FROM dbo.big) > {GUARD_ROWS} \
             BEGIN DELETE FROM dbo.big WHERE id > {GUARD_ROWS} END"
        ),
    ] {
        let events = run_query(worker, sql);
        assert!(
            matches!(events.last(), Some(Event::QueryDone { .. })),
            "{GUARD_DATABASE} could not be prepared: {sql}: {events:?}"
        );
    }
}

/// Sends one `SlowFacts` and returns what the server said of the table, failing on a reading it
/// refused: the guard runs unasked on a refusal, which is exactly what this test rules out.
fn slow_facts(
    worker: &WorkerHandle,
    request_id: u64,
    database: &str,
    schema: &str,
    table: &str,
) -> TableFacts {
    worker
        .commands
        .send(Command::SlowFacts {
            request_id,
            database: database.to_owned(),
            schema: schema.to_owned(),
            table: table.to_owned(),
            rows: None,
        })
        .unwrap();
    match worker.events.recv_timeout(QUERY_WITHIN).unwrap() {
        Event::SlowFacts {
            request_id: id,
            facts,
        } => {
            assert_eq!(id, request_id, "answered for another request");
            *facts
        }
        other => panic!("expected SlowFacts, got {other:?}"),
    }
}

/// Replaces the view `dbo.v` of [`LIVE_DATABASE`] with the source these tests read back, so the text
/// the server kept is the text written here. `CREATE VIEW` has to stand alone in its batch, hence the
/// `EXEC`.
fn create_live_view(worker: &WorkerHandle) {
    for sql in [
        "IF OBJECT_ID('dbo.v') IS NOT NULL BEGIN DROP VIEW dbo.v END",
        "EXEC('CREATE VIEW dbo.v AS SELECT t.id, t.name FROM dbo.t')",
    ] {
        let events = run_query(worker, sql);
        assert!(
            matches!(events.last(), Some(Event::QueryDone { .. })),
            "{LIVE_DATABASE}.dbo.v could not be prepared: {sql}: {events:?}"
        );
    }
}

/// Creates `dbo.o` of [`LIVE_DATABASE`] with its columns in an order that is not the alphabetical one,
/// and the view `dbo.v_o` over them, so a catalog that sorts names or guesses kinds is told apart
/// from one that keeps what the server declares.
fn create_live_reordered_objects(worker: &WorkerHandle) {
    for sql in [
        "IF OBJECT_ID('dbo.o') IS NULL BEGIN CREATE TABLE dbo.o (b int not null, a int not null) END",
        "IF OBJECT_ID('dbo.v_o') IS NOT NULL BEGIN DROP VIEW dbo.v_o END",
        "EXEC('CREATE VIEW dbo.v_o AS SELECT o.b, o.a FROM dbo.o')",
    ] {
        let events = run_query(worker, sql);
        assert!(
            matches!(events.last(), Some(Event::QueryDone { .. })),
            "{LIVE_DATABASE}.dbo.o and its view could not be prepared: {sql}: {events:?}"
        );
    }
}

/// Creates the objects the contents test reads from one query: a table of exactly three rows, a
/// view over it, a procedure, a function, and a table in a schema of its own. Every name carries
/// `y24_` so the test can tell its own objects from whatever else the database holds.
fn create_live_contents_objects(worker: &WorkerHandle) {
    for sql in [
        "IF SCHEMA_ID('y24') IS NULL BEGIN EXEC('CREATE SCHEMA y24') END",
        "IF OBJECT_ID('dbo.y24_counted') IS NULL BEGIN \
         CREATE TABLE dbo.y24_counted (n int not null); \
         INSERT INTO dbo.y24_counted VALUES (1), (2), (3) END",
        "IF OBJECT_ID('y24.y24_other') IS NULL BEGIN CREATE TABLE y24.y24_other (n int not null) END",
        "IF OBJECT_ID('dbo.y24_view') IS NOT NULL BEGIN DROP VIEW dbo.y24_view END",
        "EXEC('CREATE VIEW dbo.y24_view AS SELECT n FROM dbo.y24_counted')",
        "IF OBJECT_ID('dbo.y24_proc') IS NULL BEGIN \
         EXEC('CREATE PROCEDURE dbo.y24_proc AS SELECT 1 AS one') END",
        "IF OBJECT_ID('dbo.y24_func') IS NULL BEGIN \
         EXEC('CREATE FUNCTION dbo.y24_func() RETURNS TABLE AS RETURN (SELECT 1 AS one)') END",
    ] {
        let events = run_query(worker, sql);
        assert!(
            matches!(events.last(), Some(Event::QueryDone { .. })),
            "{LIVE_DATABASE} could not be prepared for the contents test: {sql}: {events:?}"
        );
    }
}

/// The database the connection is in, as the server itself answers it.
fn database_of(worker: &WorkerHandle) -> String {
    let events = run_query(worker, "SELECT DB_NAME() AS db");
    chunk_of(&events, 0)
        .cell(0, 0)
        .unwrap_or_default()
        .to_owned()
}

/// Runs `sql` as one query and collects its events, up to and including its end.
fn run_query(worker: &WorkerHandle, sql: &str) -> Vec<Event> {
    send_query(worker, sql, false);
    collect(worker, QUERY_WITHIN)
}

/// Runs `sql` as one query under the single-use write override, collecting its events like
/// [`run_query`].
fn run_overridden(worker: &WorkerHandle, sql: &str) -> Vec<Event> {
    send_query(worker, sql, true);
    collect(worker, QUERY_WITHIN)
}

/// Sends one `Execute` with `allow_write`; its answer is read by [`collect`].
fn send_query(worker: &WorkerHandle, sql: &str, allow_write: bool) {
    worker
        .commands
        .send(Command::Execute {
            query_id: 1,
            sql: sql.to_owned(),
            allow_write,
            statistics: false,
        })
        .unwrap();
}

/// Sends one `Explain` with `actual`; its answer is read by [`collect`].
fn send_plan(worker: &WorkerHandle, sql: &str, actual: bool) {
    worker
        .commands
        .send(Command::Explain {
            query_id: 1,
            sql: sql.to_owned(),
            actual,
        })
        .unwrap();
}

/// Asks for the plan of `sql`, estimated or of a real run, and collects its events up to and
/// including its end.
fn run_plan(worker: &WorkerHandle, sql: &str, actual: bool) -> Vec<Event> {
    send_plan(worker, sql, actual);
    collect(worker, QUERY_WITHIN)
}

/// The plan XML the UI was given, from the `Plan` event these events answer.
fn plan_xml(events: &[Event]) -> Vec<&str> {
    events
        .iter()
        .find_map(|event| match event {
            Event::Plan {
                query_id: 1, xml, ..
            } => Some(xml.iter().map(String::as_str).collect()),
            _ => None,
        })
        .unwrap_or_else(|| panic!("no Plan event for this query: {events:?}"))
}

/// Collects events until a query ends, or until `within` has gone by without one.
fn collect(worker: &WorkerHandle, within: Duration) -> Vec<Event> {
    let deadline = Instant::now() + within;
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

/// Asks the worker to cancel the query it is running and collects what it answers with, up to and
/// including the end of that query, together with how long that took. The wait before the flag goes in
/// is what makes this a cancel of the query and not of the command that starts it.
fn cancel_and_collect(worker: &WorkerHandle) -> (Vec<Event>, Duration) {
    std::thread::sleep(STARTED);
    let started = Instant::now();
    worker.cancel.store(true, Ordering::Relaxed);
    (collect(worker, QUERY_WITHIN), started.elapsed())
}

/// Collects events until the running query has sent a chunk of rows, so a cancel asked for afterwards
/// finds a query that has already delivered something, not one that has not started yet.
fn collect_until_rows(worker: &WorkerHandle) -> Vec<Event> {
    let mut events = Vec::new();
    loop {
        let event = worker.events.recv_timeout(QUERY_WITHIN).unwrap();
        assert!(
            !matches!(event, Event::QueryFailed { .. }),
            "the query failed before it sent a row: {event:?}"
        );
        let streamed = matches!(event, Event::Rows { .. });
        events.push(event);
        if streamed {
            return events;
        }
    }
}

/// How [`breaking_proxy`] breaks the connection it carries.
#[derive(Clone, Copy)]
enum Break {
    /// Sends the client [`BROKEN_HEADER`] ahead of whatever the server says next.
    Header,
    /// Closes both sockets, as a network that drops the connection does.
    Close,
}

/// A proxy for one connection to the live server that breaks it as `how` says once `trigger` is
/// set. Returns the port it listens on, which refuses every connection after the first.
fn breaking_proxy(how: Break, trigger: Arc<AtomicBool>) -> u16 {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let server = live_server();
    std::thread::spawn(move || {
        let (mut to_client, _) = listener.accept().unwrap();
        drop(listener);
        let mut from_server = TcpStream::connect((server.host.as_str(), server.port)).unwrap();
        let mut from_client = to_client.try_clone().unwrap();
        let mut to_server = from_server.try_clone().unwrap();
        std::thread::spawn(move || {
            let _ = std::io::copy(&mut from_client, &mut to_server);
            let _ = to_server.shutdown(Shutdown::Both);
        });
        from_server
            .set_read_timeout(Some(Duration::from_millis(20)))
            .unwrap();
        let mut buffer = [0; 8192];
        loop {
            if trigger.swap(false, Ordering::Relaxed) {
                match how {
                    Break::Header => {
                        if to_client.write_all(&BROKEN_HEADER).is_err() {
                            return;
                        }
                    }
                    Break::Close => {
                        let _ = to_client.shutdown(Shutdown::Both);
                        let _ = from_server.shutdown(Shutdown::Both);
                        return;
                    }
                }
            }
            match from_server.read(&mut buffer) {
                Ok(0) => return,
                Ok(read) => {
                    if to_client.write_all(&buffer[..read]).is_err() {
                        return;
                    }
                }
                Err(error)
                    if matches!(error.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut) => {}
                Err(_) => return,
            }
        }
    });
    port
}

/// A DB thread connected with `config` through a [`breaking_proxy`], and the trigger that breaks it.
fn behind_proxy(how: Break, config: ConnConfig) -> (WorkerHandle, Arc<AtomicBool>) {
    let trigger = Arc::new(AtomicBool::new(false));
    let port = breaking_proxy(how, Arc::clone(&trigger));
    let worker = connected(ConnConfig {
        host: "127.0.0.1".to_owned(),
        port,
        ..config
    });
    (worker, trigger)
}

/// Breaks the connection once the query sent before has started, and returns the message the query
/// failed with, after checking it says the connection was lost and the next run reconnects. The
/// proxy takes no second connection, so that next run fails to reopen it: it says why, the UI is
/// told the connection is gone, and the run after it finds no connection.
fn break_and_expect_lost(worker: &WorkerHandle, trigger: &AtomicBool) -> String {
    std::thread::sleep(STARTED);
    trigger.store(true, Ordering::Relaxed);
    let events = collect(worker, QUERY_WITHIN);

    let Some(Event::QueryFailed { message, .. }) = events.last() else {
        panic!("the broken query did not fail: {events:?}");
    };
    assert!(
        message.ends_with(LOST),
        "the failure is not reported as a lost connection: {message}"
    );
    assert_silent(worker, "the lost query");

    let next = run_query(worker, "SELECT 1 AS one");
    assert!(
        matches!(next.last(), Some(Event::QueryFailed { message, .. })
            if message.starts_with("reconnecting failed: ") && message.len() > "reconnecting failed: ".len()),
        "the failed reopen does not say why: {next:?}"
    );
    let event = worker.events.recv_timeout(QUERY_WITHIN).unwrap();
    assert!(
        matches!(event, Event::Disconnected),
        "the UI is not told its connection is gone: {event:?}"
    );
    assert_silent(worker, "Disconnected");
    let after = run_query(worker, "SELECT 1 AS one");
    assert!(
        matches!(after.last(), Some(Event::QueryFailed { message, .. }) if message == "not connected"),
        "the worker kept trying a connection it could not reopen: {after:?}"
    );
    message.clone()
}

/// A proxy on a fixed local port to the live server that can be killed — every connection it carries
/// closed and its port no longer listening, as a dropped VPN leaves it — and started again on the
/// same port, as the network that comes back.
struct KillableProxy {
    port: u16,
    running: Option<ProxyRun>,
}

/// One life of a [`KillableProxy`]: the flag that stops its accept loop, that loop, and the sockets of
/// every connection it carries.
struct ProxyRun {
    stop: Arc<AtomicBool>,
    acceptor: JoinHandle<()>,
    sockets: Arc<Mutex<Vec<TcpStream>>>,
}

impl KillableProxy {
    /// A proxy to the live server on a free local port.
    fn start() -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        KillableProxy {
            port,
            running: Some(serve(listener)),
        }
    }

    /// Closes every connection the proxy carries and stops listening on its port.
    fn kill(&mut self) {
        if let Some(run) = self.running.take() {
            run.stop.store(true, Ordering::Relaxed);
            run.acceptor.join().unwrap();
            for socket in run.sockets.lock().unwrap().drain(..) {
                let _ = socket.shutdown(Shutdown::Both);
            }
        }
    }

    /// Listens on the same port again.
    fn revive(&mut self) {
        assert!(self.running.is_none(), "the proxy is still running");
        self.running = Some(serve(TcpListener::bind(("127.0.0.1", self.port)).unwrap()));
    }
}

impl Drop for KillableProxy {
    fn drop(&mut self) {
        self.kill();
    }
}

/// Accepts connections on `listener` until stopped, piping each to the live server.
fn serve(listener: TcpListener) -> ProxyRun {
    let server = live_server();
    let stop = Arc::new(AtomicBool::new(false));
    let sockets = Arc::new(Mutex::new(Vec::new()));
    listener.set_nonblocking(true).unwrap();
    let acceptor = {
        let stop = Arc::clone(&stop);
        let sockets = Arc::clone(&sockets);
        std::thread::spawn(move || {
            while !stop.load(Ordering::Relaxed) {
                match listener.accept() {
                    Ok((client, _)) => {
                        client.set_nonblocking(false).unwrap();
                        let upstream =
                            TcpStream::connect((server.host.as_str(), server.port)).unwrap();
                        let mut open = sockets.lock().unwrap();
                        open.push(client.try_clone().unwrap());
                        open.push(upstream.try_clone().unwrap());
                        pipe(client.try_clone().unwrap(), upstream.try_clone().unwrap());
                        pipe(upstream, client);
                    }
                    Err(error) if error.kind() == ErrorKind::WouldBlock => {
                        std::thread::sleep(Duration::from_millis(10));
                    }
                    Err(error) => panic!("the proxy stopped accepting: {error}"),
                }
            }
        })
    };
    ProxyRun {
        stop,
        acceptor,
        sockets,
    }
}

/// Copies `from` into `to` on a thread of its own until either side closes, then closes both.
fn pipe(mut from: TcpStream, mut to: TcpStream) {
    std::thread::spawn(move || {
        let _ = std::io::copy(&mut from, &mut to);
        let _ = to.shutdown(Shutdown::Both);
        let _ = from.shutdown(Shutdown::Both);
    });
}

/// A proxy to the live server whose connections go half-open on demand: once stalled it still takes
/// every byte the client sends and keeps every socket open, but forwards nothing and answers nothing,
/// as a network that dropped the path without telling either end. It stalls itself when a packet from
/// the client ends in the text of `stall_on`, which it then drops. Returns the port it listens on.
fn half_open_proxy(stall: Arc<AtomicBool>, stall_on: Option<&str>) -> u16 {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let server = live_server();
    let stall_on: Option<Arc<[u8]>> = stall_on.map(|batch| {
        batch
            .encode_utf16()
            .flat_map(u16::to_le_bytes)
            .collect::<Vec<_>>()
            .into()
    });
    std::thread::spawn(move || {
        let mut held = Vec::new();
        while let Ok((client, _)) = listener.accept() {
            if stall.load(Ordering::Relaxed) {
                held.push(client);
                continue;
            }
            let upstream = TcpStream::connect((server.host.as_str(), server.port)).unwrap();
            forward(
                client.try_clone().unwrap(),
                upstream.try_clone().unwrap(),
                &stall,
                stall_on.clone(),
            );
            forward(upstream, client, &stall, None);
        }
    });
    port
}

/// Copies `from` into `to` on a thread of its own until either side closes; while `stall` is set it
/// reads and drops what comes. A read that ends in `stall_on` sets `stall` and is dropped.
fn forward(
    mut from: TcpStream,
    mut to: TcpStream,
    stall: &Arc<AtomicBool>,
    stall_on: Option<Arc<[u8]>>,
) {
    let stall = Arc::clone(stall);
    std::thread::spawn(move || {
        let mut buffer = [0; 8192];
        loop {
            match from.read(&mut buffer) {
                Ok(0) | Err(_) => return,
                Ok(read)
                    if stall_on
                        .as_deref()
                        .is_some_and(|batch| buffer[..read].ends_with(batch)) =>
                {
                    stall.store(true, Ordering::Relaxed);
                }
                Ok(_) if stall.load(Ordering::Relaxed) => {}
                Ok(read) => {
                    if to.write_all(&buffer[..read]).is_err() {
                        return;
                    }
                }
            }
        }
    });
}

/// A DB thread connected through a [`half_open_proxy`], and the flag that stalls it.
fn behind_half_open_proxy(read_only: bool) -> (WorkerHandle, Arc<AtomicBool>) {
    behind_proxy_stalling_on(read_only, None)
}

/// A DB thread connected through a [`half_open_proxy`] that stalls once the client sends the batch
/// `stall_on`, and the flag that says it did.
fn behind_proxy_stalling_on(
    read_only: bool,
    stall_on: Option<&str>,
) -> (WorkerHandle, Arc<AtomicBool>) {
    let stall = Arc::new(AtomicBool::new(false));
    let port = half_open_proxy(Arc::clone(&stall), stall_on);
    let worker = connected(ConnConfig {
        host: "127.0.0.1".to_owned(),
        port,
        read_only,
        ..live_server()
    });
    (worker, stall)
}

/// Waits until the proxy behind `worker` has stalled on the batch it waits for, then cancels, and
/// returns when the cancel went in.
fn cancel_once_stalled(worker: &WorkerHandle, stall: &AtomicBool) -> Instant {
    let deadline = Instant::now() + QUERY_WITHIN;
    while !stall.load(Ordering::Relaxed) {
        assert!(Instant::now() < deadline, "the proxy never saw the batch");
        std::thread::sleep(Duration::from_millis(10));
    }
    std::thread::sleep(STARTED);
    worker.cancel.store(true, Ordering::Relaxed);
    Instant::now()
}

/// Makes `login` fresh on the server, with the server's own test password, so no login the server
/// came with is touched. Each cancel test owns one login: they run in parallel and would otherwise
/// drop and disable each other's login while its query runs.
fn scratch_login(keeper: &WorkerHandle, login: &str) {
    for sql in [
        format!(
            "IF EXISTS (SELECT 1 FROM sys.server_principals WHERE name = '{login}') \
             DROP LOGIN [{login}]"
        ),
        format!(
            "CREATE LOGIN [{login}] WITH PASSWORD = {}",
            sql_literal(&live_password())
        ),
    ] {
        assert!(
            matches!(
                run_query(keeper, &sql).last(),
                Some(Event::QueryDone { .. })
            ),
            "{login} could not be prepared: {sql}"
        );
    }
}

/// Lets that login go again; the next run of these tests makes its own.
fn drop_scratch_login(keeper: &WorkerHandle, login: &str) {
    let _ = run_query(
        keeper,
        &format!(
            "IF EXISTS (SELECT 1 FROM sys.server_principals WHERE name = '{login}') \
             DROP LOGIN [{login}]"
        ),
    );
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
            Event::Plan { .. } => "plan".to_owned(),
            // What the server says besides rows has tests of its own; the order of sets, rows and
            // the end is what this sequence is about.
            Event::Info { .. } | Event::StatementDone { .. } | Event::BatchError { .. } => continue,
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
        "int",
        "filters and sort key on the SQL type name"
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

// The backstop of a read-only connection has to be open while its batches run, without costing it
// anything it is allowed to read. @@TRANCOUNT is the server's own witness: a query that reads 1 while
// the query before it left its transaction open would read 2, nested one level deeper.
#[test]
#[ignore = "needs MSSQL_TEST_HOST, MSSQL_TEST_PORT and MSSQL_TEST_PASSWORD"]
fn a_read_only_connection_reads_its_rows_inside_a_transaction_it_closes() {
    let worker = read_only_worker();

    let events = run_query(&worker, "SELECT 1 AS one");
    assert_eq!(sequence(&events), ["started(0)", "rows(0)", "done"]);
    assert_eq!(chunk_of(&events, 0).cell(0, 0), Some("1"));

    for _ in 0..2 {
        let events = run_query(&worker, "SELECT @@TRANCOUNT AS trancount");
        assert_eq!(
            chunk_of(&events, 0).cell(0, 0),
            Some("1"),
            "one transaction for this query, not one nested in the transaction before it"
        );
    }
}

// The rollback also has to run after a batch that failed with the transaction still open: an open
// transaction holds its locks for every later query on the connection.
#[test]
#[ignore = "needs MSSQL_TEST_HOST, MSSQL_TEST_PORT and MSSQL_TEST_PASSWORD"]
fn the_rollback_runs_after_a_batch_that_failed() {
    let worker = read_only_worker();

    let events = run_query(&worker, "SELECT CAST('x' AS int)");
    assert!(
        matches!(events.last(), Some(Event::QueryFailed { message, .. })
            if message.contains("Conversion failed")),
        "the server's own conversion error: {events:?}"
    );

    let events = run_query(&worker, "SELECT @@TRANCOUNT AS trancount");
    assert_eq!(
        chunk_of(&events, 0).cell(0, 0),
        Some("1"),
        "the failed query left its transaction open, so this one nests in it"
    );
}

// A refused script must never reach the server: the backstop can only undo what the server already
// did, so the witness is an allowed batch of the same script whose effect no rollback undoes.
#[test]
#[ignore = "needs MSSQL_TEST_HOST, MSSQL_TEST_PORT and MSSQL_TEST_PASSWORD"]
fn a_read_only_connection_refuses_a_write_before_sending_it() {
    let worker = read_only_worker();

    let events = run_query(
        &worker,
        "SELECT 1 AS x INTO #written\nGO\nSET LOCK_TIMEOUT 5000",
    );
    assert_eq!(
        sequence(&events),
        ["failed"],
        "no set was announced and no row came back: nothing ran"
    );
    assert!(
        matches!(events.last(), Some(Event::QueryFailed { message, .. })
            if message.starts_with("read-only connection:")),
        "the user sees the gate's own words: {events:?}"
    );

    let events = run_query(&worker, "SELECT @@LOCK_TIMEOUT AS lock_timeout");
    assert_ne!(
        chunk_of(&events, 0).cell(0, 0),
        Some("5000"),
        "the refused script reached the server: its SET took effect"
    );
}

// History and favorites are keyed on the database the server names, so the app has to know that a
// profile without a database runs its queries in master.
#[test]
#[ignore = "needs MSSQL_TEST_HOST, MSSQL_TEST_PORT and MSSQL_TEST_PASSWORD"]
fn connecting_without_a_database_reports_master_as_its_context() {
    let mut config = live_server();
    config.database = None;
    let worker = connect(config);

    let event = worker.events.recv_timeout(QUERY_WITHIN).unwrap();
    assert!(
        matches!(event, Event::ContextChanged(key)
            if key.database == "master" && !key.server_name.is_empty()),
        "the server names itself and the database the connection is in"
    );
}

// A script that moves the connection has to report where it landed, or the queries after it are
// filed under a database they never ran in.
#[test]
#[ignore = "needs MSSQL_TEST_HOST, MSSQL_TEST_PORT and MSSQL_TEST_PASSWORD"]
fn a_use_in_a_script_reports_the_new_context() {
    let worker = connected_worker();

    let events = run_query(&worker, "USE tempdb; SELECT DB_NAME() AS db");
    assert!(matches!(events.last(), Some(Event::QueryDone { .. })));
    assert_eq!(chunk_of(&events, 0).cell(0, 0), Some("tempdb"));

    let event = worker.events.recv_timeout(QUERY_WITHIN).unwrap();
    assert!(
        matches!(event, Event::ContextChanged(key) if key.database == "tempdb"),
        "the context of the query that moved the connection follows it"
    );
}

// Every command re-reads the context, but only a change may reach the UI, which reloads history and
// favorite tables over it.
#[test]
#[ignore = "needs MSSQL_TEST_HOST, MSSQL_TEST_PORT and MSSQL_TEST_PASSWORD"]
fn the_same_database_is_reported_once() {
    let worker = connected_worker();

    assert!(matches!(
        run_query(&worker, "SELECT 1 AS a").last(),
        Some(Event::QueryDone { .. })
    ));
    assert!(
        matches!(
            worker.events.recv_timeout(SILENCE),
            Err(RecvTimeoutError::Timeout)
        ),
        "the context query ran, found no change, and had nothing to say"
    );
}

// The explorer and the history panel follow the connection's database, so UseDatabase has to move it
// and report the database it moved to.
#[test]
#[ignore = "needs MSSQL_TEST_HOST, MSSQL_TEST_PORT and MSSQL_TEST_PASSWORD"]
fn use_database_moves_the_connection_to_another_database() {
    let worker = connected_worker();

    let event = use_database(&worker, "tempdb");
    assert!(matches!(event, Event::ContextChanged(key) if key.database == "tempdb"));

    let events = run_query(&worker, "SELECT DB_NAME() AS db");
    assert_eq!(
        chunk_of(&events, 0).cell(0, 0),
        Some("tempdb"),
        "the connection itself moved, not only its report"
    );
}

// A database the login cannot open has to answer UseFailed with the name it was given, and leave the
// connection where it was: a silent no-op runs the next query against the wrong database.
#[test]
#[ignore = "needs MSSQL_TEST_HOST, MSSQL_TEST_PORT and MSSQL_TEST_PASSWORD"]
fn use_database_reports_a_database_it_cannot_open() {
    let worker = connected_worker();
    let before = database_of(&worker);

    let event = use_database(&worker, "NoSuchDatabaseHere");
    assert!(
        matches!(event, Event::UseFailed { database, message }
            if database == "NoSuchDatabaseHere" && !message.is_empty()),
        "the user is told which database failed, in the server's words"
    );

    assert_eq!(
        database_of(&worker),
        before,
        "the connection moved even though the USE failed"
    );
}

// UseDatabase puts a name the user typed straight into SQL: it has to reach the server as one quoted
// identifier, or the rest of it runs as a statement of its own and switches the connection.
#[test]
#[ignore = "needs MSSQL_TEST_HOST, MSSQL_TEST_PORT and MSSQL_TEST_PASSWORD"]
fn use_database_quotes_a_name_that_would_end_the_use_statement() {
    let worker = connected_worker();
    let before = database_of(&worker);

    let event = use_database(&worker, "tempdb; SELECT 1 --");
    assert!(
        matches!(event, Event::UseFailed { database: ref name, .. } if name == "tempdb; SELECT 1 --"),
        "the server was not told to open one database called that: {event:?}"
    );
    assert_eq!(
        database_of(&worker),
        before,
        "the injected statement ran: the name went into the batch unquoted"
    );
}

// The gate and the backstop belong to a read-only connection: on any other one a write runs, and
// stays run, exactly as it did before.
#[test]
#[ignore = "needs MSSQL_TEST_HOST, MSSQL_TEST_PORT and MSSQL_TEST_PASSWORD"]
fn a_normal_connection_runs_its_writes_and_keeps_them() {
    let worker = connected_worker();

    let events = run_query(&worker, "SELECT 1 AS x INTO #kept");
    assert!(
        matches!(events.last(), Some(Event::QueryDone { .. })),
        "a write was refused on a connection that is not read-only"
    );

    let events = run_query(&worker, "SELECT COUNT(*) AS n FROM #kept");
    assert_eq!(
        chunk_of(&events, 0).cell(0, 0),
        Some("1"),
        "#kept is gone: a transaction was wrapped around a connection that asked for none"
    );
}

// The single-use override skips the gate and the backstop transaction for one command: a write that
// survives it is the witness that no transaction was opened, and the query behind it has to be gated
// again.
#[test]
#[ignore = "needs MSSQL_TEST_HOST, MSSQL_TEST_PORT and MSSQL_TEST_PASSWORD"]
fn the_write_override_runs_one_script_on_a_read_only_connection_and_gates_the_next() {
    let worker = read_only_worker();

    let events = run_overridden(&worker, "SELECT 1 AS x INTO #overridden");
    assert!(
        matches!(events.last(), Some(Event::QueryDone { .. })),
        "the gate still refused a script the UI allowed once: {events:?}"
    );

    let events = run_query(&worker, "SELECT COUNT(*) AS n FROM #overridden");
    assert_eq!(
        chunk_of(&events, 0).cell(0, 0),
        Some("1"),
        "#overridden is gone: the override ran its script inside the backstop transaction"
    );

    let events = run_query(&worker, "SELECT 1 AS x INTO #again");
    assert!(
        matches!(events.last(), Some(Event::QueryFailed { message, .. })
            if message.starts_with("read-only connection:")),
        "the override carried over to the next query: {events:?}"
    );
}

// `allow_write` is the override of a read-only gate: on a connection with no gate it may not change
// anything, not even open a transaction of its own.
#[test]
#[ignore = "needs MSSQL_TEST_HOST, MSSQL_TEST_PORT and MSSQL_TEST_PASSWORD"]
fn the_write_override_changes_nothing_on_a_normal_connection() {
    let worker = connected_worker();

    let events = run_overridden(&worker, "SELECT 1 AS x INTO #unchanged");
    assert!(
        matches!(events.last(), Some(Event::QueryDone { .. })),
        "a write was refused on a connection that is not read-only: {events:?}"
    );

    let events = run_query(&worker, "SELECT COUNT(*) AS n FROM #unchanged");
    assert_eq!(
        chunk_of(&events, 0).cell(0, 0),
        Some("1"),
        "#unchanged is gone: the override wrapped a transaction around a connection that asked for none"
    );
}

/// The messages the worker forwarded for query 1, in order, as `info text`, `rows n` and `error text`.
fn messages_of(events: &[Event]) -> Vec<String> {
    events
        .iter()
        .filter_map(|event| match event {
            Event::Info { message, .. } => Some(format!("info {message}")),
            Event::StatementDone { rows, .. } => Some(format!("rows {rows}")),
            Event::BatchError { message, .. } => Some(format!("error {message}")),
            _ => None,
        })
        .collect()
}

// Catches a worker that forwards rows only: a PRINT never reaches the Messages tab.
#[test]
#[ignore = "needs MSSQL_TEST_HOST, MSSQL_TEST_PORT and MSSQL_TEST_PASSWORD"]
fn a_print_reaches_the_ui_next_to_the_rows() {
    let worker = connected_worker();

    let events = run_query(&worker, "PRINT 'hello'; SELECT 1 AS one");

    assert_eq!(messages_of(&events), ["info hello", "rows 1"]);
    assert!(
        matches!(events.last(), Some(Event::QueryDone { .. })),
        "{events:?}"
    );
}

// Catches a worker that drops the DONE counts of a write run under the override: the UI shows 0 rows.
#[test]
#[ignore = "needs MSSQL_TEST_HOST, MSSQL_TEST_PORT and MSSQL_TEST_PASSWORD"]
fn an_update_under_the_override_reports_its_rows_affected() {
    let worker = read_only_worker();

    let events = run_overridden(
        &worker,
        "CREATE TABLE #counted (n int); INSERT INTO #counted VALUES (1), (2), (3); \
         UPDATE #counted SET n = n + 1;",
    );

    assert_eq!(messages_of(&events), ["rows 3", "rows 3"]);
}

// Catches a worker that reports only the first error of a batch.
#[test]
#[ignore = "needs MSSQL_TEST_HOST, MSSQL_TEST_PORT and MSSQL_TEST_PASSWORD"]
fn every_error_of_a_batch_reaches_the_ui() {
    let worker = connected_worker();

    let events = run_query(
        &worker,
        "RAISERROR('first', 16, 1); RAISERROR('second', 16, 1);",
    );

    let errors = messages_of(&events);
    assert_eq!(errors.len(), 2, "{events:?}");
    assert!(
        errors[0].contains("first") && errors[1].contains("second"),
        "{errors:?}"
    );
    assert!(
        matches!(events.last(), Some(Event::QueryFailed { message, .. })
        if message.contains("first")),
        "{events:?}"
    );
}

// A cancel has to reach a query that is still waiting for its first row, and the connection it drops
// has to come back in the database that query ran in: without the reconnect every later query answers
// "not connected", and without the USE it runs in the login's default database.
#[test]
#[ignore = "needs MSSQL_TEST_HOST, MSSQL_TEST_PORT and MSSQL_TEST_PASSWORD"]
fn cancelling_a_query_that_waits_for_its_first_row_reopens_the_connection() {
    let worker = connected_worker();
    assert!(
        matches!(use_database(&worker, "tempdb"), Event::ContextChanged(key)
            if key.database == "tempdb"),
        "the connection did not move to tempdb before the query was cancelled"
    );

    send_query(&worker, "WAITFOR DELAY '00:00:30'; SELECT 1 AS one", false);
    let (events, took) = cancel_and_collect(&worker);

    assert!(
        matches!(events.last(), Some(Event::QueryFailed { message, .. }) if message == "cancelled"),
        "the cancel did not end a query that had sent nothing: {events:?}"
    );
    assert!(
        took < CANCEL_WITHIN,
        "the cancel took {took:?} to reach the query and reopen its connection"
    );
    assert!(
        matches!(
            worker.events.recv_timeout(SILENCE),
            Err(RecvTimeoutError::Timeout)
        ),
        "the reopened connection reported a context the UI already had"
    );
    assert_eq!(
        database_of(&worker),
        "tempdb",
        "the reopened connection does not run in the database the cancelled query ran in"
    );
}

// The rows a cancelled query already sent stay sent: they are off the server, and the UI keeps showing
// them under the failure that follows.
#[test]
#[ignore = "needs MSSQL_TEST_HOST, MSSQL_TEST_PORT and MSSQL_TEST_PASSWORD"]
fn a_cancel_keeps_the_rows_the_query_already_sent() {
    let worker = connected_worker();

    // The row is a batch of its own, so it is on its way to the UI before the batch that never ends.
    send_query(
        &worker,
        "SELECT 1 AS one\nGO\nWAITFOR DELAY '00:00:30'",
        false,
    );
    let mut events = collect_until_rows(&worker);
    let (rest, _) = cancel_and_collect(&worker);
    events.extend(rest);

    assert_eq!(
        sequence(&events),
        ["started(0)", "rows(0)", "failed"],
        "the row the query sent before it stopped is gone from the grid"
    );
    assert_eq!(chunks(&events), [(0, 1)]);
    assert!(
        matches!(events.last(), Some(Event::QueryFailed { message, .. }) if message == "cancelled"),
        "the user is told the query was cancelled, not what the server made of it: {events:?}"
    );
}

// A cancel has to reach a query whose rows keep coming faster than the worker looks at the flag: a
// stream that never pauses would otherwise run to its end while the user watches a query he stopped.
#[test]
#[ignore = "needs MSSQL_TEST_HOST, MSSQL_TEST_PORT and MSSQL_TEST_PASSWORD"]
fn cancelling_a_query_that_streams_rows_faster_than_the_poll_stops_it() {
    let worker = connected_worker();

    send_query(
        &worker,
        "SELECT TOP 5000000 a.object_id FROM sys.all_objects a CROSS JOIN sys.all_objects b",
        false,
    );
    let mut events = collect_until_rows(&worker);
    let (rest, took) = cancel_and_collect(&worker);
    events.extend(rest);

    assert!(
        matches!(events.last(), Some(Event::QueryFailed { message, .. }) if message == "cancelled"),
        "the flag was never read while the rows kept coming: {events:?}"
    );
    assert!(
        took < CANCEL_WITHIN,
        "the cancel took {took:?} to reach a query that was streaming"
    );
    let rows: usize = chunks(&events).iter().map(|(_, rows)| rows).sum();
    assert!(
        rows < 1_000_000,
        "the query ran on past the cancel: {rows} rows came through"
    );
}

// The flag the UI set for a query that ended without reading it, or for no query at all, may not eat
// the next one: the worker clears it before it starts an `Execute`.
#[test]
#[ignore = "needs MSSQL_TEST_HOST, MSSQL_TEST_PORT and MSSQL_TEST_PASSWORD"]
fn a_stale_cancel_flag_does_not_stop_the_next_query() {
    let worker = connected_worker();

    worker.cancel.store(true, Ordering::Relaxed);
    // Long enough that a flag left standing is seen by the worker's first look at it.
    let events = run_query(&worker, "WAITFOR DELAY '00:00:00.300'; SELECT 1 AS one");

    assert!(
        matches!(events.last(), Some(Event::QueryDone { .. })),
        "a query nobody asked to cancel was cancelled: {events:?}"
    );
    assert_eq!(chunk_of(&events, 0).cell(0, 0), Some("1"));
}

/// 50 000 rows, streamed faster than the worker's cancel poll.
const FIFTY_THOUSAND_ROWS: &str =
    "SELECT TOP 50000 a.object_id FROM sys.all_objects a CROSS JOIN sys.all_objects b";

/// Collects events until the running query pauses, and returns them with the `Paused` last.
fn collect_until_paused(worker: &WorkerHandle) -> Vec<Event> {
    let mut events = Vec::new();
    loop {
        let event = worker.events.recv_timeout(QUERY_WITHIN).unwrap();
        assert!(
            !matches!(event, Event::QueryDone { .. } | Event::QueryFailed { .. }),
            "the query ended instead of pausing: {event:?}"
        );
        let paused = matches!(event, Event::Paused { .. });
        events.push(event);
        if paused {
            return events;
        }
    }
}

/// The rows the `Rows` events of `events` carry together.
fn rows_in(events: &[Event]) -> usize {
    chunks(events).iter().map(|(_, rows)| rows).sum()
}

// A query that reads past its allowance, or one that never resumes, fills memory or hangs the tab:
// it pauses at exactly the allowance with every row it read on screen, reads on to a raised
// allowance, and runs to its end once the allowance is lifted.
#[test]
#[ignore = "needs MSSQL_TEST_HOST, MSSQL_TEST_PORT and MSSQL_TEST_PASSWORD"]
fn a_query_pauses_at_its_allowance_and_resumes_when_it_grows() {
    let worker = connected_worker();
    worker.allowance.store(1_000, Ordering::Relaxed);

    send_query(&worker, FIFTY_THOUSAND_ROWS, false);
    let first = collect_until_paused(&worker);
    assert_eq!(
        rows_in(&first),
        1_000,
        "rows held back or read past the pause"
    );
    assert!(
        matches!(
            first.last(),
            Some(Event::Paused {
                query_id: 1,
                rows: 1_000
            })
        ),
        "{:?}",
        first.last()
    );
    assert!(
        matches!(
            worker.events.recv_timeout(SILENCE),
            Err(RecvTimeoutError::Timeout)
        ),
        "a paused query kept sending"
    );

    worker.allowance.store(2_000, Ordering::Relaxed);
    let second = collect_until_paused(&worker);
    assert_eq!(rows_in(&second), 1_000);
    assert!(
        matches!(second.last(), Some(Event::Paused { rows: 2_000, .. })),
        "{:?}",
        second.last()
    );

    worker.allowance.store(u64::MAX, Ordering::Relaxed);
    let rest = collect(&worker, QUERY_WITHIN);
    assert!(
        matches!(
            rest.last(),
            Some(Event::QueryDone {
                total_rows: 50_000,
                ..
            })
        ),
        "{:?}",
        rest.last()
    );
    assert_eq!(rows_in(&first) + rows_in(&second) + rows_in(&rest), 50_000);
}

// Load all asks for the total before it lifts the allowance: the count must come from a connection
// of its own, give the rows the run would return, and leave the paused stream as it was.
#[test]
#[ignore = "needs MSSQL_TEST_HOST, MSSQL_TEST_PORT and MSSQL_TEST_PASSWORD"]
fn the_count_of_a_paused_run_runs_on_its_own_connection() {
    let worker = connected_worker();
    worker.allowance.store(1_000, Ordering::Relaxed);
    send_query(&worker, FIFTY_THOUSAND_ROWS, false);
    let first = collect_until_paused(&worker);
    let query = count_query(&format!("{FIFTY_THOUSAND_ROWS} ORDER BY 1")).unwrap();

    let total = count_rows(
        live_server(),
        query,
        Arc::new(AtomicBool::new(false)),
        || {},
    )
    .recv_timeout(QUERY_WITHIN)
    .unwrap();

    assert_eq!(total, Ok(50_000));
    assert_eq!(
        total.map(|total| total - rows_in(&first) as u64),
        Ok(49_000),
        "the question reads 49 000 more"
    );
    assert!(
        matches!(
            worker.events.recv_timeout(SILENCE),
            Err(RecvTimeoutError::Timeout)
        ),
        "the count disturbed the paused stream"
    );
    worker.allowance.store(u64::MAX, Ordering::Relaxed);
    let rest = collect(&worker, QUERY_WITHIN);
    assert_eq!(rows_in(&first) + rows_in(&rest), 50_000);
}

// A count that outlives the link that asked for it keeps a thread and a session talking to the
// server after the user disconnected. The cancel flag the link closes has to end the count within
// a second and take its connection with it, so the server stops holding that session.
#[test]
#[ignore = "needs MSSQL_TEST_HOST, MSSQL_TEST_PORT and MSSQL_TEST_PASSWORD"]
fn closing_the_link_ends_a_running_count_and_its_session() {
    let keeper = connected_worker();
    scratch_login(&keeper, COUNT_LOGIN);
    let cancel = Arc::new(AtomicBool::new(false));
    // The count thread's last act is its notify: the moment it sends on this channel is the moment
    // the thread is over and its connection is closed.
    let (thread_over, over) = std::sync::mpsc::channel();
    let answer = count_rows(
        ConnConfig {
            user: COUNT_LOGIN.to_owned(),
            ..live_server()
        },
        SLOW_COUNT.to_owned(),
        Arc::clone(&cancel),
        move || {
            let _ = thread_over.send(());
        },
    );

    // The count is on the server before the link closes.
    sessions_of(&keeper, COUNT_LOGIN, 1);
    cancel.store(true, Ordering::Relaxed);

    over.recv_timeout(COUNT_GONE_WITHIN)
        .expect("the count thread was still running a second after the cancel");
    assert_eq!(
        answer.recv_timeout(SILENCE),
        Ok(Err(COUNT_CANCELLED.to_owned())),
        "the count answered instead of stopping"
    );
    // The server stopped holding the count's session: its socket went with the thread.
    sessions_of(&keeper, COUNT_LOGIN, 0);
    drop_scratch_login(&keeper, COUNT_LOGIN);
}

// A cancel that lands while the count is still opening its connection has to end it too: without
// it the count sits out its ten-second connect budget on a half-open socket nobody asked for.
#[test]
#[ignore = "needs MSSQL_TEST_HOST, MSSQL_TEST_PORT and MSSQL_TEST_PASSWORD"]
fn a_count_cancelled_while_it_connects_ends_within_a_second() {
    // A proxy that accepts and never answers: the login reaches it, the server never sees it.
    let stall = Arc::new(AtomicBool::new(true));
    let port = half_open_proxy(Arc::clone(&stall), None);
    let cancel = Arc::new(AtomicBool::new(false));
    let (thread_over, over) = std::sync::mpsc::channel();
    let answer = count_rows(
        ConnConfig {
            host: "127.0.0.1".to_owned(),
            port,
            ..live_server()
        },
        SLOW_COUNT.to_owned(),
        Arc::clone(&cancel),
        move || {
            let _ = thread_over.send(());
        },
    );

    std::thread::sleep(STARTED);
    cancel.store(true, Ordering::Relaxed);

    over.recv_timeout(COUNT_GONE_WITHIN)
        .expect("the count was still opening its connection a second after the cancel");
    assert_eq!(
        answer.recv_timeout(SILENCE),
        Ok(Err(COUNT_CANCELLED.to_owned())),
        "the count waited for the connect instead of stopping"
    );
}

// Stop on a paused run must end it like any cancel and leave a connection that runs the next query:
// a pause that ignored the flag, or a socket left half-read, leaves the link busy for good.
#[test]
#[ignore = "needs MSSQL_TEST_HOST, MSSQL_TEST_PORT and MSSQL_TEST_PASSWORD"]
fn a_cancel_while_paused_ends_the_query_and_the_connection_runs_the_next() {
    let worker = connected_worker();
    worker.allowance.store(1_000, Ordering::Relaxed);

    send_query(&worker, FIFTY_THOUSAND_ROWS, false);
    let mut events = collect_until_paused(&worker);
    let started = Instant::now();
    worker.cancel.store(true, Ordering::Relaxed);
    events.extend(collect(&worker, QUERY_WITHIN));

    assert!(
        matches!(events.last(), Some(Event::QueryFailed { message, .. }) if message == "cancelled"),
        "{events:?}"
    );
    assert!(
        started.elapsed() < CANCEL_WITHIN,
        "the pause held the cancel back"
    );
    assert_eq!(
        rows_in(&events),
        1_000,
        "the rows read before the pause are gone"
    );

    worker.allowance.store(u64::MAX, Ordering::Relaxed);
    let next = run_query(&worker, "SELECT 1 AS one");
    assert!(
        matches!(next.last(), Some(Event::QueryDone { .. })),
        "{next:?}"
    );
    assert_eq!(chunk_of(&next, 0).cell(0, 0), Some("1"));
}

// A pause after the last allowed row, not on the row past it, hangs a result of exactly the
// allowance in `Paused` instead of ending it.
#[test]
#[ignore = "needs MSSQL_TEST_HOST, MSSQL_TEST_PORT and MSSQL_TEST_PASSWORD"]
fn a_result_of_exactly_the_allowance_ends_without_a_pause() {
    let worker = connected_worker();
    worker.allowance.store(1_000, Ordering::Relaxed);

    let events = run_query(
        &worker,
        "SELECT TOP 1000 a.object_id FROM sys.all_objects a CROSS JOIN sys.all_objects b",
    );

    assert!(
        !events
            .iter()
            .any(|event| matches!(event, Event::Paused { .. })),
        "{events:?}"
    );
    assert!(
        matches!(
            events.last(),
            Some(Event::QueryDone {
                total_rows: 1_000,
                ..
            })
        ),
        "{:?}",
        events.last()
    );
}

// A counter per set or per batch lets a script of several statements read the allowance once for
// each of them: the run pauses on the rows of all its sets and batches together.
#[test]
#[ignore = "needs MSSQL_TEST_HOST, MSSQL_TEST_PORT and MSSQL_TEST_PASSWORD"]
fn the_allowance_counts_the_rows_of_every_set_and_batch_of_the_run() {
    let worker = connected_worker();
    worker.allowance.store(1_000, Ordering::Relaxed);
    let select = "SELECT TOP 400 a.object_id FROM sys.all_objects a CROSS JOIN sys.all_objects b";

    send_query(
        &worker,
        &format!("{select};\n{select};\nGO\n{select}"),
        false,
    );
    let paused = collect_until_paused(&worker);
    assert_eq!(chunks(&paused), [(0, 400), (1, 400), (2, 200)]);
    assert!(
        matches!(paused.last(), Some(Event::Paused { rows: 1_000, .. })),
        "{:?}",
        paused.last()
    );

    worker.allowance.store(u64::MAX, Ordering::Relaxed);
    let rest = collect(&worker, QUERY_WITHIN);
    assert!(
        matches!(
            rest.last(),
            Some(Event::QueryDone {
                total_rows: 1_200,
                ..
            })
        ),
        "{:?}",
        rest.last()
    );
}

// The plan an actual run reports comes as a row after the data rows: counted against the allowance,
// it pauses a run that read no more rows than it was allowed.
#[test]
#[ignore = "needs MSSQL_TEST_HOST, MSSQL_TEST_PORT and MSSQL_TEST_PASSWORD"]
fn the_plan_of_an_actual_run_does_not_count_against_the_allowance() {
    let worker = connected_worker();
    worker.allowance.store(5, Ordering::Relaxed);

    let events = run_plan(&worker, "SELECT TOP 5 name FROM sys.objects", true);

    assert_eq!(sequence(&events), ["started(0)", "rows(0)", "plan", "done"]);
    assert!(
        matches!(events.last(), Some(Event::QueryDone { total_rows: 5, .. })),
        "{:?}",
        events.last()
    );
}

// A cancel whose connection cannot reopen still ends the query for the UI, and then tells him the
// connection is gone: the order is the one his status bar and his Run button follow.
#[test]
#[ignore = "needs MSSQL_TEST_HOST, MSSQL_TEST_PORT and MSSQL_TEST_PASSWORD"]
fn a_cancel_whose_connection_cannot_reopen_reports_disconnected() {
    let keeper = connected_worker();
    scratch_login(&keeper, CANCEL_DISCONNECT_LOGIN);

    let mut config = live_server();
    config.user = CANCEL_DISCONNECT_LOGIN.to_owned();
    let worker = connected(config);

    send_query(&worker, "WAITFOR DELAY '00:00:30'; SELECT 1 AS one", false);
    assert!(
        matches!(
            run_query(
                &keeper,
                &format!("ALTER LOGIN [{CANCEL_DISCONNECT_LOGIN}] DISABLE")
            )
            .last(),
            Some(Event::QueryDone { .. })
        ),
        "{CANCEL_DISCONNECT_LOGIN} could not be disabled while its query ran"
    );
    let (events, _) = cancel_and_collect(&worker);

    assert!(
        matches!(events.last(), Some(Event::QueryFailed { message, .. }) if message == "cancelled"),
        "the cancelled query is not reported just because its connection cannot reopen: {events:?}"
    );
    let event = worker.events.recv_timeout(QUERY_WITHIN).unwrap();
    assert!(
        matches!(event, Event::Disconnected),
        "the UI is not told its connection is gone: {event:?}"
    );

    let events = run_query(&worker, "SELECT 1 AS one");
    assert!(
        matches!(events.last(), Some(Event::QueryFailed { message, .. }) if message == "not connected"),
        "the worker kept a connection the UI was told had failed: {events:?}"
    );

    drop_scratch_login(&keeper, CANCEL_DISCONNECT_LOGIN);
}

// A reconnect does not always get back into the database the cancelled query ran in, and the UI has
// to be told which one it did land in: history and favorite tables are loaded over the database the
// connection is really in, and the next query runs there too.
#[test]
#[ignore = "needs MSSQL_TEST_HOST, MSSQL_TEST_PORT and MSSQL_TEST_PASSWORD"]
fn a_reconnect_that_cannot_move_back_reports_the_database_it_landed_in() {
    let keeper = connected_worker();
    create_live_database(&keeper);
    scratch_login(&keeper, CANCEL_CONTEXT_LOGIN);
    for sql in [
        format!(
            "USE [{LIVE_DATABASE}]; IF DATABASE_PRINCIPAL_ID('{CANCEL_CONTEXT_LOGIN}') IS NOT NULL \
             DROP USER [{CANCEL_CONTEXT_LOGIN}]"
        ),
        format!(
            "USE [{LIVE_DATABASE}]; CREATE USER [{CANCEL_CONTEXT_LOGIN}] \
             FOR LOGIN [{CANCEL_CONTEXT_LOGIN}]"
        ),
    ] {
        assert!(
            matches!(
                run_query(&keeper, &sql).last(),
                Some(Event::QueryDone { .. })
            ),
            "{CANCEL_CONTEXT_LOGIN} could not be made a user of {LIVE_DATABASE}: {sql}"
        );
    }

    let mut config = live_server();
    config.user = CANCEL_CONTEXT_LOGIN.to_owned();
    let worker = connected(config);
    assert!(
        matches!(use_database(&worker, LIVE_DATABASE), Event::ContextChanged(key)
            if key.database == LIVE_DATABASE),
        "{CANCEL_CONTEXT_LOGIN} did not move into {LIVE_DATABASE}"
    );

    send_query(&worker, "WAITFOR DELAY '00:00:30'; SELECT 1 AS one", false);
    // The session already inside is left alone; it is the reconnect's `USE` this shuts out.
    assert!(
        matches!(
            run_query(
                &keeper,
                &format!("USE [{LIVE_DATABASE}]; DENY CONNECT TO [{CANCEL_CONTEXT_LOGIN}]")
            )
            .last(),
            Some(Event::QueryDone { .. })
        ),
        "{CANCEL_CONTEXT_LOGIN} could not be shut out of {LIVE_DATABASE} while its query ran"
    );
    let (events, _) = cancel_and_collect(&worker);

    assert!(
        matches!(events.last(), Some(Event::QueryFailed { message, .. }) if message == "cancelled"),
        "the query was not cancelled: {events:?}"
    );
    let event = worker.events.recv_timeout(QUERY_WITHIN).unwrap();
    assert!(
        matches!(&event, Event::ContextChanged(key) if key.database != LIVE_DATABASE),
        "the UI keeps believing the connection is in {LIVE_DATABASE}: {event:?}"
    );

    let events = run_query(&worker, "SELECT DB_NAME() AS db");
    assert_ne!(
        chunk_of(&events, 0).cell(0, 0),
        Some(LIVE_DATABASE),
        "the reconnect did land in {LIVE_DATABASE}, so the DENY never took effect and the test \
         proved nothing"
    );

    let _ = run_query(
        &keeper,
        &format!(
            "USE [{LIVE_DATABASE}]; IF DATABASE_PRINCIPAL_ID('{CANCEL_CONTEXT_LOGIN}') IS NOT NULL \
             DROP USER [{CANCEL_CONTEXT_LOGIN}]"
        ),
    );
    drop_scratch_login(&keeper, CANCEL_CONTEXT_LOGIN);
}

// The tree starts at the root: a root listing no database, or answering under another request id,
// leaves the user an explorer that never opens.
#[test]
#[ignore = "needs MSSQL_TEST_HOST, MSSQL_TEST_PORT and MSSQL_TEST_PASSWORD"]
fn the_databases_node_lists_master() {
    let worker = connected_worker();

    let node = Node::Databases;
    let event = explore(&worker, 1, &node);
    let names = names_of(&event, 1, &node);
    assert!(names.contains(&"master"), "master missing from {names:?}");
}

// `SET ROWCOUNT 2` stays on the user's session: the explorer read the databases through it and listed
// 2 of them, so a tree must not take the session's row limit.
#[test]
#[ignore = "needs MSSQL_TEST_HOST, MSSQL_TEST_PORT and MSSQL_TEST_PASSWORD"]
fn the_explorer_lists_every_database_under_a_session_rowcount() {
    let worker = connected_worker();
    let node = Node::Databases;
    let all = names_of(&explore(&worker, 1, &node), 1, &node).len();
    assert!(all > 2, "the server needs more than 2 databases, has {all}");

    run_query(&worker, "SET ROWCOUNT 2");
    let event = explore(&worker, 2, &node);
    assert_eq!(names_of(&event, 2, &node).len(), all);
}

// `SET SHOWPLAN_XML ON` stays on the user's session: the explorer got a plan instead of rows and
// listed nothing, and the SET itself must still reach the server.
#[test]
#[ignore = "needs MSSQL_TEST_HOST, MSSQL_TEST_PORT and MSSQL_TEST_PASSWORD"]
fn the_explorer_lists_every_database_under_a_session_showplan() {
    let worker = connected_worker();
    let node = Node::Databases;
    let all = names_of(&explore(&worker, 1, &node), 1, &node).len();

    run_query(&worker, "SET SHOWPLAN_XML ON");
    let event = explore(&worker, 2, &node);
    assert_eq!(names_of(&event, 2, &node).len(), all);
}

// The explorer's fix must not eat the user's SET: if the SET never reaches the main session, the
// chip lies and the editor runs unlimited.
#[test]
#[ignore = "needs MSSQL_TEST_HOST, MSSQL_TEST_PORT and MSSQL_TEST_PASSWORD"]
fn a_showplan_set_stays_on_the_main_session_after_the_explorer_read() {
    let worker = connected_worker();
    run_query(&worker, "SET SHOWPLAN_XML ON");
    explore(&worker, 1, &Node::Databases);

    let events = run_query(&worker, "SELECT 1 AS one");
    let plan_column = events.iter().any(|event| {
        matches!(event, Event::ResultStarted { columns, .. }
            if columns.iter().any(|column| column.name.contains("Showplan")))
    });
    assert!(plan_column, "the session lost its SHOWPLAN: {events:?}");
}

// Completion reads the catalog and the definition pane the source: ROWCOUNT cut the catalog, TEXTSIZE
// the source, when they ran on the user's session.
#[test]
#[ignore = "needs MSSQL_TEST_HOST, MSSQL_TEST_PORT and MSSQL_TEST_PASSWORD"]
fn catalog_and_definition_are_whole_under_session_rowcount_and_textsize() {
    let worker = connected_worker();
    create_live_database(&worker);
    create_live_view(&worker);
    create_live_reordered_objects(&worker);
    let whole = objects_of(&load_catalog(&worker, LIVE_DATABASE), LIVE_DATABASE).len();
    assert!(whole > 1, "the database needs more than one catalog row");

    run_query(&worker, "SET ROWCOUNT 1");
    run_query(&worker, "SET TEXTSIZE 10");
    let event = load_catalog(&worker, LIVE_DATABASE);
    assert_eq!(objects_of(&event, LIVE_DATABASE).len(), whole);

    let event = definition(&worker, 3, LIVE_DATABASE, "dbo", "v");
    assert!(
        definition_text(&event, 3).contains("FROM dbo.t"),
        "the source was cut short: {event:?}"
    );
}

// A string inside a procedure body finds the procedure, a column name finds its table, and each
// hit names its database and says where it matched: LIKE on the name alone misses the body.
#[test]
#[ignore = "needs MSSQL_TEST_HOST, MSSQL_TEST_PORT and MSSQL_TEST_PASSWORD"]
fn search_finds_a_string_inside_a_procedure_body() {
    let worker = connected_worker();
    create_live_database(&worker);
    for sql in [
        "IF OBJECT_ID('dbo.p_search') IS NOT NULL BEGIN DROP PROCEDURE dbo.p_search END",
        "EXEC('CREATE PROCEDURE dbo.p_search AS SELECT ''zebra_marker_q'' AS x')",
    ] {
        let events = run_query(&worker, sql);
        assert!(
            matches!(events.last(), Some(Event::QueryDone { .. })),
            "{sql}: {events:?}"
        );
    }

    let search = |term: &str| {
        worker
            .commands
            .send(Command::Search {
                request_id: 9,
                database: LIVE_DATABASE.to_owned(),
                term: term.to_owned(),
            })
            .unwrap();
        match worker.events.recv_timeout(QUERY_WITHIN).unwrap() {
            Event::SearchHits {
                request_id: 9,
                database,
                hits,
            } => {
                assert_eq!(database, LIVE_DATABASE);
                hits
            }
            other => panic!("the search was not answered with hits: {other:?}"),
        }
    };

    let hits = search("ZEBRA_marker_q");
    assert_eq!(hits.len(), 1, "{hits:?}");
    assert_eq!(
        (
            hits[0].schema.as_str(),
            hits[0].object.as_str(),
            hits[0].kind,
            hits[0].matched
        ),
        ("dbo", "p_search", ObjectKind::Procedure, MatchIn::Source)
    );
    assert_eq!(hits[0].database, LIVE_DATABASE);

    for sql in [
        "IF OBJECT_ID('dbo.t_search_cols') IS NULL BEGIN CREATE TABLE dbo.t_search_cols (zq_col_marker int not null) END",
        "IF OBJECT_ID('dbo.v_search') IS NOT NULL BEGIN DROP VIEW dbo.v_search END",
        "EXEC('CREATE VIEW dbo.v_search AS SELECT 1 AS one /* zq_view_marker */')",
        "IF OBJECT_ID('dbo.f_search') IS NOT NULL BEGIN DROP FUNCTION dbo.f_search END",
        "EXEC('CREATE FUNCTION dbo.f_search() RETURNS TABLE AS RETURN (SELECT 1 AS one /* zq_func_marker */)')",
    ] {
        let events = run_query(&worker, sql);
        assert!(
            matches!(events.last(), Some(Event::QueryDone { .. })),
            "{sql}: {events:?}"
        );
    }
    let hits = search("zq_col_marker");
    assert_eq!(hits.len(), 1, "{hits:?}");
    assert_eq!(
        (
            hits[0].object.as_str(),
            hits[0].kind,
            hits[0].matched,
            hits[0].column.as_str()
        ),
        (
            "t_search_cols",
            ObjectKind::Table,
            MatchIn::Column,
            "zq_col_marker"
        )
    );
    let hits = search("zq_view_marker");
    assert_eq!(
        (hits[0].object.as_str(), hits[0].kind, hits[0].matched),
        ("v_search", ObjectKind::View, MatchIn::Source)
    );
    let hits = search("zq_func_marker");
    assert_eq!(
        (hits[0].object.as_str(), hits[0].kind, hits[0].matched),
        ("f_search", ObjectKind::Function, MatchIn::Source)
    );

    let hits = search("p_search");
    assert!(
        hits.iter()
            .any(|hit| hit.object == "p_search" && hit.matched == MatchIn::Name),
        "{hits:?}"
    );
    assert!(
        search("p%search").is_empty(),
        "a % in the term is no wildcard"
    );
}

// Health follows the main connection's database: a reader that stayed in the first database would
// report the figures of the wrong one, and a session ROWCOUNT would cut them.
#[test]
#[ignore = "needs MSSQL_TEST_HOST, MSSQL_TEST_PORT and MSSQL_TEST_PASSWORD"]
fn health_follows_the_database_under_a_session_rowcount() {
    let worker = connected_worker();
    create_live_database(&worker);
    run_query(&worker, "SET ROWCOUNT 1");

    let figures = |worker: &WorkerHandle, database: &str| {
        assert!(matches!(
            use_database(worker, database),
            Event::ContextChanged(_)
        ));
        match health(worker) {
            Event::Health(health) => health
                .items
                .into_iter()
                .filter(|item| item.label != "Uptime" && item.label != "Memory")
                .map(|item| (item.label, item.value))
                .collect::<Vec<_>>(),
            other => panic!("expected Health: {other:?}"),
        }
    };
    let master = figures(&worker, "master");
    let user = figures(&worker, LIVE_DATABASE);
    assert!(!master.is_empty() && !user.is_empty());
    assert_ne!(master, user, "both reads answered for the same database");
}

// A node the server cannot read has to come back as ExploreFailed with the server's own words: an
// empty Explored tells the user the branch holds nothing, and a fixed message tells him nothing.
#[test]
#[ignore = "needs MSSQL_TEST_HOST, MSSQL_TEST_PORT and MSSQL_TEST_PASSWORD"]
fn exploring_a_database_that_is_not_there_fails_with_the_server_words() {
    let worker = connected_worker();
    let before = database_of(&worker);

    let node = Node::Schemas {
        database: "osprey_no_such_db".to_owned(),
    };
    let event = explore(&worker, 9, &node);
    assert!(
        matches!(&event, Event::ExploreFailed { request_id: 9, node: failed, message }
            if *failed == node && message.contains("osprey_no_such_db")),
        "the user sees which node failed, in the server's words: {event:?}"
    );

    assert_eq!(
        database_of(&worker),
        before,
        "the connection was unusable after the catalog query failed"
    );
}

// The explorer reads databases other than the current one, so an Explore may not report a context:
// the UI reloads its history and favorite tables over every ContextChanged it sees.
#[test]
#[ignore = "needs MSSQL_TEST_HOST, MSSQL_TEST_PORT and MSSQL_TEST_PASSWORD"]
fn exploring_another_database_leaves_the_connection_where_it_was() {
    let worker = connected_worker();
    assert!(
        matches!(use_database(&worker, "tempdb"), Event::ContextChanged(key)
            if key.database == "tempdb")
    );

    let node = Node::Schemas {
        database: "master".to_owned(),
    };
    assert!(
        matches!(explore(&worker, 1, &node), Event::Explored { .. }),
        "the schemas of master, read from tempdb"
    );
    assert!(
        matches!(
            worker.events.recv_timeout(SILENCE),
            Err(RecvTimeoutError::Timeout)
        ),
        "an Explore reported a context the connection never moved to"
    );
    assert_eq!(
        database_of(&worker),
        "tempdb",
        "the catalog query itself moved the connection"
    );
}

// The tree asks a database for its whole object list in one query: an object of a schema the user
// never opened missing from it, a kind mapped to the wrong branch, or a row count that is not the
// metadata figure makes the tree wrong at a glance, and a count that counts the rows costs the
// database a full scan for a number it already knows.
#[test]
#[ignore = "needs MSSQL_TEST_HOST, MSSQL_TEST_PORT and MSSQL_TEST_PASSWORD"]
fn contents_lists_every_object_of_a_database_with_its_kind_and_row_count() {
    let worker = connected_worker();
    create_live_database(&worker);
    create_live_contents_objects(&worker);

    let node = Node::Contents {
        database: LIVE_DATABASE.to_owned(),
    };
    let event = explore(&worker, 7, &node);
    let objects = contents_of(&event, 7, &node);

    let listed = |schema: &str, name: &str| -> (ObjectKind, Option<u64>) {
        objects
            .iter()
            .find(|object| object.schema == schema && object.name == name)
            .map(|object| (object.kind, object.rows))
            .unwrap_or_else(|| panic!("{LIVE_DATABASE}.{schema}.{name} is listed: {objects:?}"))
    };

    assert_eq!(
        listed("dbo", "y24_counted"),
        (ObjectKind::Table, Some(3)),
        "a table of three rows is counted three, from the partition metadata"
    );
    assert_eq!(
        listed("dbo", "y24_view"),
        (ObjectKind::View, None),
        "a view is listed as a view and carries no count"
    );
    assert_eq!(
        listed("dbo", "y24_proc"),
        (ObjectKind::Procedure, None),
        "a procedure is listed, with its schema"
    );
    assert_eq!(
        listed("dbo", "y24_func"),
        (ObjectKind::Function, None),
        "and so is a function"
    );
    assert_eq!(
        listed("y24", "y24_other").0,
        ObjectKind::Table,
        "a table of a schema the user never opened is in the same answer"
    );
    assert!(
        objects.iter().all(|object| matches!(
            object.kind,
            ObjectKind::Table | ObjectKind::View | ObjectKind::Procedure | ObjectKind::Function
        )),
        "the answer holds nothing but the kinds the tree lists: {objects:?}"
    );
}

// Every node below the root names its database: one reading the session's database instead shows
// the schemas of wherever the connection happens to be, and columns in anything but column_id order
// generate a column list that does not match the table.
#[test]
#[ignore = "needs MSSQL_TEST_HOST, MSSQL_TEST_PORT and MSSQL_TEST_PASSWORD"]
fn a_database_shows_its_schemas_its_tables_and_their_columns_in_order() {
    let worker = connected_worker();
    create_live_database(&worker);
    // The tree is read from a session in an empty database: from inside the database it lists, an
    // unqualified query would answer the same names for the wrong reason.
    assert!(
        matches!(use_database(&worker, "tempdb"), Event::ContextChanged(key)
            if key.database == "tempdb")
    );

    let node = Node::Schemas {
        database: LIVE_DATABASE.to_owned(),
    };
    let event = explore(&worker, 1, &node);
    let schemas = names_of(&event, 1, &node);
    assert!(
        schemas.contains(&"dbo"),
        "dbo missing from the schemas of {LIVE_DATABASE}: {schemas:?}"
    );

    let node = Node::Objects {
        database: LIVE_DATABASE.to_owned(),
        schema: "dbo".to_owned(),
        kind: ObjectKind::Table,
    };
    let event = explore(&worker, 2, &node);
    let tables = names_of(&event, 2, &node);
    assert!(
        tables.contains(&"t"),
        "t missing from the tables of {LIVE_DATABASE}.dbo: {tables:?}"
    );

    let node = Node::Columns {
        database: LIVE_DATABASE.to_owned(),
        schema: "dbo".to_owned(),
        object: "t".to_owned(),
    };
    let event = explore(&worker, 3, &node);
    assert_eq!(
        children_of(&event, 3, &node),
        [
            Item {
                name: "id".to_owned(),
                detail: "int not null".to_owned(),
            },
            Item {
                name: "name".to_owned(),
                detail: "nvarchar(50) null".to_owned(),
            },
        ],
        "the columns of {LIVE_DATABASE}.dbo.t, as declared"
    );
}

// read_only belongs to the connection it was opened with: the connection after a Disconnect is gated
// by its own profile, not by the one before it.
#[test]
#[ignore = "needs MSSQL_TEST_HOST, MSSQL_TEST_PORT and MSSQL_TEST_PASSWORD"]
fn disconnecting_clears_the_read_only_of_the_connection_before_it() {
    let worker = read_only_worker();
    worker.commands.send(Command::Disconnect).unwrap();
    assert!(matches!(
        worker.events.recv_timeout(QUERY_WITHIN).unwrap(),
        Event::Disconnected
    ));

    worker
        .commands
        .send(Command::Connect(live_server()))
        .unwrap();
    assert!(matches!(
        worker.events.recv_timeout(QUERY_WITHIN).unwrap(),
        Event::Connected { .. }
    ));
    skip_context(&worker);

    let events = run_query(&worker, "SELECT 1 AS x INTO #again");
    assert!(
        matches!(events.last(), Some(Event::QueryDone { .. })),
        "the new connection was still gated by the profile of the old one"
    );
}

// A connect that failed is reported as no connection, so the worker may not keep the connection it
// was replacing: a query after it would run where the UI can no longer see one.
#[test]
#[ignore = "needs MSSQL_TEST_HOST, MSSQL_TEST_PORT and MSSQL_TEST_PASSWORD"]
fn a_failed_connect_clears_the_connection_it_replaces() {
    let worker = read_only_worker();
    let mut unreachable = live_server();
    unreachable.host = "example.test".to_owned();
    worker.commands.send(Command::Connect(unreachable)).unwrap();

    assert!(matches!(
        worker.events.recv_timeout(QUERY_WITHIN).unwrap(),
        Event::ConnectFailed { .. }
    ));

    worker
        .commands
        .send(Command::Execute {
            query_id: 3,
            sql: "SELECT 1".to_owned(),
            allow_write: false,
            statistics: false,
        })
        .unwrap();
    assert!(
        matches!(worker.events.recv_timeout(QUERY_WITHIN).unwrap(),
            Event::QueryFailed { query_id: 3, message } if message == "not connected"),
        "a query ran on a connection the UI was told had failed"
    );
}

// An estimated plan is the server's own XML for the script, and nothing of that script runs: the UI
// gets one document per statement, and no result set is announced for it — a set opened for a plan
// would put plan XML in the grid.
#[test]
#[ignore = "needs MSSQL_TEST_HOST, MSSQL_TEST_PORT and MSSQL_TEST_PASSWORD"]
fn an_estimated_plan_is_plan_xml_and_opens_no_result_set() {
    let worker = connected_worker();

    let events = run_plan(&worker, "SELECT * FROM sys.objects", false);
    assert_eq!(sequence(&events), ["plan", "done"]);
    assert!(
        matches!(events.last(), Some(Event::QueryDone { total_rows: 0, .. })),
        "a script that never ran has no rows to count"
    );

    let xml = plan_xml(&events);
    assert_eq!(xml.len(), 1, "one plan for the one statement");
    assert!(
        xml[0].contains("<ShowPlanXML"),
        "the plan is the server's own showplan XML: {}",
        xml[0]
    );

    // SHOWPLAN_XML is off again: the run after the plan answers with rows, not with a plan.
    let events = run_query(&worker, "SELECT 1 AS one");
    assert_eq!(
        sequence(&events),
        ["started(0)", "rows(0)", "done"],
        "the session was still planning, so this run came back as a plan"
    );
    assert_eq!(chunk_of(&events, 0).cell(0, 0), Some("1"));
}

// Nothing of an estimated plan executes, so the read-only gate is not asked about it — and the write
// it planned is still not there afterwards. The trancount probe witnesses the backstop transaction
// being closed again: a rollback sent while the server was still planning would leave it open, and
// this query's own transaction would nest in it.
#[test]
#[ignore = "needs MSSQL_TEST_HOST, MSSQL_TEST_PORT and MSSQL_TEST_PASSWORD"]
fn an_estimated_plan_on_a_read_only_connection_is_not_refused_and_writes_nothing() {
    let worker = read_only_worker();

    let events = run_plan(&worker, "SELECT 1 AS x INTO #planned", false);
    assert_eq!(
        sequence(&events),
        ["plan", "done"],
        "the gate refused a script the server never runs"
    );

    let events = run_query(
        &worker,
        "SELECT OBJECT_ID('tempdb..#planned') AS t, @@TRANCOUNT AS trancount",
    );
    assert_eq!(
        chunk_of(&events, 0).cell(0, 0),
        None,
        "the planned SELECT INTO really ran"
    );
    assert_eq!(
        chunk_of(&events, 0).cell(0, 1),
        Some("1"),
        "one transaction for this probe, not one nested in a transaction the plan left open"
    );
}

// A script that changes the plan request itself would have its later batches run for real, with the
// gate skipped because an estimated plan runs nothing: such a script is refused before a byte of it
// goes out, on a writable connection as on a read-only one.
#[test]
#[ignore = "needs MSSQL_TEST_HOST, MSSQL_TEST_PORT and MSSQL_TEST_PASSWORD"]
fn an_estimated_plan_that_changes_showplan_is_refused_on_any_connection() {
    for worker in [read_only_worker(), connected_worker()] {
        let events = run_plan(
            &worker,
            "SET SHOWPLAN_XML OFF\nGO\nSELECT 1 AS x INTO #planned",
            false,
        );
        assert_eq!(sequence(&events), ["failed"], "no plan came back");
        assert!(
            matches!(events.last(), Some(Event::QueryFailed { message, .. })
                if message.starts_with("an estimated plan may not change")),
            "the user sees why the plan was refused: {events:?}"
        );

        let events = run_query(&worker, "SELECT OBJECT_ID('tempdb..#planned') AS t");
        assert_eq!(
            chunk_of(&events, 0).cell(0, 0),
            None,
            "the refused script still ran its SELECT INTO"
        );
    }
}

// Every batch of the script is planned for itself: an XML list started over per batch would leave the
// UI with the plan of the last batch only.
#[test]
#[ignore = "needs MSSQL_TEST_HOST, MSSQL_TEST_PORT and MSSQL_TEST_PASSWORD"]
fn an_estimated_plan_comes_as_one_document_per_batch() {
    let worker = connected_worker();

    let events = run_plan(&worker, "SELECT 1 AS one\nGO\nSELECT 2 AS two", false);
    assert_eq!(sequence(&events), ["plan", "done"]);
    assert_eq!(
        plan_xml(&events).len(),
        2,
        "one plan for each of the two batches"
    );
}

// An actual plan is a run: the grid gets its rows as usual, and the plan of that run comes as one
// document beside them, without a result set of its own.
#[test]
#[ignore = "needs MSSQL_TEST_HOST, MSSQL_TEST_PORT and MSSQL_TEST_PASSWORD"]
fn an_actual_plan_streams_its_rows_and_adds_one_plan() {
    let worker = connected_worker();

    let events = run_plan(&worker, "SELECT TOP 5 name FROM sys.objects", true);
    assert_eq!(sequence(&events), ["started(0)", "rows(0)", "plan", "done"]);
    assert_eq!(chunks(&events), [(0, 5)], "the run really read five rows");
    assert!(
        matches!(events.last(), Some(Event::QueryDone { total_rows: 5, .. })),
        "the rows of the run count, the XML of the plan does not"
    );

    let xml = plan_xml(&events);
    assert_eq!(xml.len(), 1, "one plan for the one statement");
    assert!(
        xml[0].contains("<ShowPlanXML"),
        "an actual plan is the server's own showplan XML: {}",
        xml[0]
    );

    // STATISTICS XML is off again: the run after the plan carries no plan.
    let events = run_query(&worker, "SELECT 1 AS one");
    assert_eq!(
        sequence(&events),
        ["started(0)", "rows(0)", "done"],
        "the session was still reporting statistics, so this run came with a plan"
    );
}

// Comparing a varchar column with an nvarchar literal converts the column: the actual plan carries
// a `PlanAffectingConvert` on the operator, and the parser hands it on for the plan view's badge.
#[test]
#[ignore = "needs MSSQL_TEST_HOST, MSSQL_TEST_PORT and MSSQL_TEST_PASSWORD"]
fn an_actual_plan_with_an_implicit_conversion_carries_the_warning() {
    let worker = connected_worker();

    let events = run_plan(
        &worker,
        "CREATE TABLE #converted (id int NOT NULL, v varchar(20) NOT NULL); \
         CREATE INDEX ix_converted_v ON #converted (v); \
         SELECT id FROM #converted WHERE v = N'x'",
        true,
    );

    let warned = plan_xml(&events)
        .into_iter()
        .flat_map(|xml| osprey::model::plan::parse_showplan(xml).unwrap())
        .flat_map(|plan| plan.roots)
        .any(|root| has_warning(&root, "PlanAffectingConvert"));
    assert!(warned, "no PlanAffectingConvert in {events:?}");
}

/// Whether `node` or an operator below it carries the warning `name`.
fn has_warning(node: &osprey::model::plan::PlanNode, name: &str) -> bool {
    node.warnings.iter().any(|warning| warning == name)
        || node.children.iter().any(|child| has_warning(child, name))
}

// A plan set is no set in the grid's numbering and no statement loses its plan: with two statements
// the second result set is still set 1, and both statements come back planned.
#[test]
#[ignore = "needs MSSQL_TEST_HOST, MSSQL_TEST_PORT and MSSQL_TEST_PASSWORD"]
fn an_actual_plan_numbers_only_its_result_sets_and_plans_every_statement() {
    let worker = connected_worker();

    // Over real tables: the server plans no constant SELECT, so it reports no actual plan for one.
    let events = run_plan(
        &worker,
        "SELECT TOP 1 name FROM sys.objects; SELECT TOP 1 name FROM sys.columns",
        true,
    );
    assert_eq!(
        sequence(&events),
        [
            "started(0)",
            "rows(0)",
            "started(1)",
            "rows(1)",
            "plan",
            "done"
        ],
        "a plan set numbered as a result set would push the second set to started(2)"
    );
    assert_eq!(chunks(&events), [(0, 1), (1, 1)]);
    assert!(
        matches!(events.last(), Some(Event::QueryDone { total_rows: 2, .. })),
        "both statements ran, and neither plan's XML counts as a row"
    );
    assert_eq!(
        plan_xml(&events).len(),
        2,
        "one plan for each of the two statements"
    );
}

// An actual plan really runs its script, so the read-only gate stands between it and a write, exactly
// as it does for a run.
#[test]
#[ignore = "needs MSSQL_TEST_HOST, MSSQL_TEST_PORT and MSSQL_TEST_PASSWORD"]
fn an_actual_plan_on_a_read_only_connection_is_refused_before_it_runs() {
    let worker = read_only_worker();

    let events = run_plan(&worker, "SELECT 1 AS x INTO #written", true);
    assert_eq!(
        sequence(&events),
        ["failed"],
        "nothing ran and no plan came back"
    );
    assert!(
        matches!(events.last(), Some(Event::QueryFailed { message, .. })
            if message.starts_with("read-only connection:")),
        "the user sees the gate's own words: {events:?}"
    );

    let events = run_query(&worker, "SELECT OBJECT_ID('tempdb..#written') AS t");
    assert_eq!(
        chunk_of(&events, 0).cell(0, 0),
        None,
        "the refused plan still ran its SELECT INTO"
    );
}

// The plan request is undone after a batch that failed, for both kinds of plan, and the plans of the
// batches that did come back are still sent: a session left planning would answer every later run
// with a plan instead of rows.
#[test]
#[ignore = "needs MSSQL_TEST_HOST, MSSQL_TEST_PORT and MSSQL_TEST_PASSWORD"]
fn a_plan_with_a_failing_batch_still_turns_its_request_off() {
    for actual in [false, true] {
        let worker = connected_worker();

        // Over a real table: a constant SELECT is never planned, so it reports no actual plan.
        let events = run_plan(
            &worker,
            "SELECT TOP 1 name FROM sys.objects\nGO\nSELECT * FROM dbo.no_such_table",
            actual,
        );
        let mut expected = if actual {
            vec!["started(0)", "rows(0)"]
        } else {
            Vec::new()
        };
        expected.extend(["plan", "failed"]);
        assert_eq!(
            sequence(&events),
            expected,
            "the plan of the batch that came back is held back by the one that failed \
             (actual: {actual})"
        );
        assert_eq!(
            plan_xml(&events).len(),
            1,
            "the failed batch has no plan (actual: {actual})"
        );

        let events = run_query(&worker, "SELECT 1 AS one");
        assert_eq!(
            sequence(&events),
            ["started(0)", "rows(0)", "done"],
            "the failed plan left the session planning, so this run came back as a plan \
             (actual: {actual})"
        );
    }
}

// A plan request is cancelled like the run it plans: the query stops, its connection goes with it and
// reopens, and the session that answers afterwards plans nothing.
#[test]
#[ignore = "needs MSSQL_TEST_HOST, MSSQL_TEST_PORT and MSSQL_TEST_PASSWORD"]
fn cancelling_a_plan_reopens_the_connection_it_cancelled() {
    let worker = connected_worker();

    send_plan(&worker, "WAITFOR DELAY '00:00:30'", true);
    let (events, took) = cancel_and_collect(&worker);
    assert!(
        matches!(events.last(), Some(Event::QueryFailed { message, .. }) if message == "cancelled"),
        "the cancel did not end a plan request that had sent nothing: {events:?}"
    );
    assert!(
        took < CANCEL_WITHIN,
        "the cancel took {took:?} to reach the plan request and reopen its connection"
    );

    let events = run_query(&worker, "SELECT 1 AS one");
    assert_eq!(
        sequence(&events),
        ["started(0)", "rows(0)", "done"],
        "the reopened connection was still asking for plans"
    );
}

// A table has no stored source, so its script is built from its columns, and a view's is what the
// server kept of its CREATE. Both are asked for from a session in another database: only the database
// in the request can find them there.
#[test]
#[ignore = "needs MSSQL_TEST_HOST, MSSQL_TEST_PORT and MSSQL_TEST_PASSWORD"]
fn a_table_and_a_view_answer_the_source_of_the_object_that_was_asked_for() {
    let worker = connected_worker();
    create_live_database(&worker);
    create_live_view(&worker);
    assert!(
        matches!(use_database(&worker, "tempdb"), Event::ContextChanged(key)
            if key.database == "tempdb")
    );

    let event = definition(&worker, 1, LIVE_DATABASE, "dbo", "t");
    let table = definition_text(&event, 1);
    assert!(
        table.contains("CREATE TABLE [dbo].[t]") && table.contains("[id] INT NOT NULL"),
        "{LIVE_DATABASE}.dbo.t as a script: {table}"
    );

    let event = definition(&worker, 2, LIVE_DATABASE, "dbo", "v");
    let view = definition_text(&event, 2);
    assert!(
        view.contains("CREATE VIEW") && view.contains("FROM dbo.t"),
        "{LIVE_DATABASE}.dbo.v as the source it was created from: {view}"
    );
}

// Completion and quick search read a whole database in one go: every object carries its kind as the
// server types it and its columns in declared order, which for `dbo.o` is not the alphabetical one.
#[test]
#[ignore = "needs MSSQL_TEST_HOST, MSSQL_TEST_PORT and MSSQL_TEST_PASSWORD"]
fn a_database_answers_its_objects_with_their_columns_in_declared_order() {
    let worker = connected_worker();
    create_live_database(&worker);
    create_live_reordered_objects(&worker);
    // From a session in another database: an unqualified catalog query answers tempdb instead.
    assert!(
        matches!(use_database(&worker, "tempdb"), Event::ContextChanged(key)
            if key.database == "tempdb")
    );

    let event = load_catalog(&worker, LIVE_DATABASE);
    let objects = objects_of(&event, LIVE_DATABASE);

    assert_eq!(
        object_of(objects, "dbo", "t"),
        Some((ObjectKind::Table, vec!["id", "name"])),
        "{LIVE_DATABASE}.dbo.t in its own catalog: {objects:?}"
    );
    assert_eq!(
        object_of(objects, "dbo", "o"),
        Some((ObjectKind::Table, vec!["b", "a"])),
        "{LIVE_DATABASE}.dbo.o as declared, not sorted by name: {objects:?}"
    );
    assert_eq!(
        object_of(objects, "dbo", "v_o"),
        Some((ObjectKind::View, vec!["b", "a"])),
        "{LIVE_DATABASE}.dbo.v_o typed by the server, not guessed: {objects:?}"
    );
}

// An object the server does not have fails the request it was asked under: an error answered under
// another id, or as a Definition with empty text, leaves the pane blank without a word why.
#[test]
#[ignore = "needs MSSQL_TEST_HOST, MSSQL_TEST_PORT and MSSQL_TEST_PASSWORD"]
fn an_object_that_is_not_there_fails_the_definition_it_was_asked_for() {
    let worker = connected_worker();
    create_live_database(&worker);

    let event = definition(&worker, 3, LIVE_DATABASE, "dbo", "no_such_object");
    assert!(
        matches!(&event, Event::DefinitionFailed { request_id, message }
            if *request_id == 3 && message.contains("no_such_object")),
        "a missing object in a database that is there: {event:?}"
    );
}

// A catalog that cannot be read has no event of its own to fail with: left silent, completion and
// quick search stay empty and the status line never says why.
#[test]
#[ignore = "needs MSSQL_TEST_HOST, MSSQL_TEST_PORT and MSSQL_TEST_PASSWORD"]
fn a_catalog_that_cannot_be_read_names_the_database_it_failed_to_read() {
    let worker = connected_worker();

    let event = load_catalog(&worker, MISSING_DATABASE);
    assert!(
        matches!(&event, Event::UseFailed { database, message }
            if database == MISSING_DATABASE && !message.is_empty()),
        "the catalog of a database that is not there answered nothing: {event:?}"
    );
}

/// Sends one `Health` and returns the event that answers it.
fn health(worker: &WorkerHandle) -> Event {
    worker.commands.send(Command::Health).unwrap();
    worker.events.recv_timeout(QUERY_WITHIN).unwrap()
}

/// The labels of the items of a `Health` event.
fn health_labels(event: &Event) -> Vec<&str> {
    match event {
        Event::Health(health) => health.items.iter().map(|i| i.label.as_str()).collect(),
        other => panic!("expected Health: {other:?}"),
    }
}

// The figures are per current database: master and a user database must both answer the five
// figures the DBA looks at first, or the pill shows nothing for the database being worked in.
#[test]
#[ignore = "needs MSSQL_TEST_HOST, MSSQL_TEST_PORT and MSSQL_TEST_PASSWORD"]
fn health_reports_uptime_disk_log_recovery_and_blocked_on_master_and_a_user_database() {
    let worker = connected_worker();
    create_live_database(&worker);

    for database in ["master", LIVE_DATABASE] {
        assert!(
            matches!(use_database(&worker, database), Event::ContextChanged(_)),
            "{database} could not be entered"
        );
        let event = health(&worker);
        let labels = health_labels(&event);
        for wanted in [
            "Uptime",
            "Disk",
            "Log",
            "Recovery model",
            "Blocked requests",
        ] {
            assert!(
                labels.iter().any(|label| label.starts_with(wanted)),
                "{database} reports no {wanted}: {labels:?}"
            );
        }
        let Event::Health(health) = &event else {
            unreachable!()
        };
        assert!(
            health.items.iter().all(|i| !i.value.starts_with("n/a")),
            "sa can read every figure of {database}: {:?}",
            health.items
        );
    }
}

// A login without VIEW SERVER STATE must still get the figures it may read: one refused query that
// failed the whole read would leave the pill grey for every restricted login.
#[test]
#[ignore = "needs MSSQL_TEST_HOST, MSSQL_TEST_PORT and MSSQL_TEST_PASSWORD"]
fn a_figure_the_login_may_not_read_says_what_it_needs_and_the_others_still_report() {
    const LOGIN: &str = "osprey_live_health";
    let keeper = connected_worker();
    scratch_login(&keeper, LOGIN);

    let worker = connected(ConnConfig {
        user: LOGIN.to_owned(),
        ..live_server()
    });
    let event = health(&worker);
    drop_scratch_login(&keeper, LOGIN);

    let Event::Health(health) = &event else {
        panic!("expected Health: {event:?}");
    };
    let uptime = health.items.iter().find(|i| i.label == "Uptime").unwrap();
    assert!(
        uptime.value.starts_with("n/a (needs VIEW SERVER"),
        "uptime of a login without server state: {uptime:?}"
    );
    assert!(
        health
            .items
            .iter()
            .any(|i| i.label == "Recovery model" && !i.value.starts_with("n/a")),
        "the recovery model needs no permission: {:?}",
        health.items
    );
}

// Health is a fixed read: a read-only connection must still get it, or the pill stays grey exactly
// on the shared servers the read-only mode is for.
#[test]
#[ignore = "needs MSSQL_TEST_HOST, MSSQL_TEST_PORT and MSSQL_TEST_PASSWORD"]
fn a_read_only_connection_still_gets_its_health() {
    let worker = read_only_worker();

    let event = health(&worker);
    assert!(
        matches!(&event, Event::Health(h) if !h.items.is_empty()),
        "health on a read-only connection: {event:?}"
    );
}

// A login that may read server state but not msdb gets a backups item naming the permission it
// lacks, while the figures it may read still report.
#[test]
#[ignore = "needs MSSQL_TEST_HOST, MSSQL_TEST_PORT and MSSQL_TEST_PASSWORD"]
fn an_unreadable_msdb_makes_the_backups_item_name_the_permission() {
    const LOGIN: &str = "osprey_live_health_msdb";
    let keeper = connected_worker();
    scratch_login(&keeper, LOGIN);
    for sql in [
        "USE master".to_owned(),
        format!("GRANT VIEW SERVER STATE TO [{LOGIN}]"),
        "USE msdb".to_owned(),
        format!("DROP USER IF EXISTS [{LOGIN}]"),
        format!("CREATE USER [{LOGIN}] FOR LOGIN [{LOGIN}]"),
        format!("DENY SELECT ON dbo.backupset TO [{LOGIN}]"),
        "USE master".to_owned(),
    ] {
        let events = run_query(&keeper, &sql);
        assert!(
            matches!(events.last(), Some(Event::QueryDone { .. })),
            "{sql}: {events:?}"
        );
    }

    let worker = connected(ConnConfig {
        user: LOGIN.to_owned(),
        ..live_server()
    });
    let event = health(&worker);
    for sql in [
        "USE msdb",
        &format!("DROP USER IF EXISTS [{LOGIN}]"),
        "USE master",
    ] {
        let _ = run_query(&keeper, sql);
    }
    drop_scratch_login(&keeper, LOGIN);

    let Event::Health(health) = &event else {
        panic!("expected Health: {event:?}");
    };
    let backups = health.items.iter().find(|i| i.label == "Backups");
    assert!(
        matches!(backups, Some(i) if i.value == "n/a (needs SELECT)"),
        "backups of a login without msdb: {:?}",
        health.items
    );
    for wanted in ["Uptime", "Log", "Blocked requests"] {
        assert!(
            health
                .items
                .iter()
                .any(|i| i.label == wanted && !i.value.starts_with("n/a")),
            "{wanted} needs only server state: {:?}",
            health.items
        );
    }
}

// tiberius gives up on a result after 30 s unless told otherwise, and then leaves its connection out
// of step with the server: a 40-second query has to bring both its sets.
#[test]
#[ignore = "needs MSSQL_TEST_HOST, MSSQL_TEST_PORT and MSSQL_TEST_PASSWORD"]
fn a_query_longer_than_thirty_seconds_returns_every_set() {
    let worker = connected_worker();

    send_query(
        &worker,
        "SELECT 1 AS one WAITFOR DELAY '00:00:40' SELECT 2 AS two",
        false,
    );
    let events = collect(&worker, LONG_QUERY_WITHIN);

    assert!(
        matches!(events.last(), Some(Event::QueryDone { .. })),
        "the long query did not finish: {events:?}"
    );
    assert_eq!(chunk_of(&events, 0).cell(0, 0), Some("1"));
    assert_eq!(chunk_of(&events, 1).cell(0, 0), Some("2"));
}

// A client that read a broken answer is out of step with the server and fails every later query
// with "left out of sync"; the worker drops it, and a reopen that fails tells the UI.
#[test]
#[ignore = "needs MSSQL_TEST_HOST, MSSQL_TEST_PORT and MSSQL_TEST_PASSWORD"]
fn a_protocol_error_drops_the_connection_and_a_failed_reopen_disconnects() {
    let (worker, trigger) = behind_proxy(Break::Header, live_server());

    send_query(&worker, "WAITFOR DELAY '00:00:05'; SELECT 1 AS one", false);
    break_and_expect_lost(&worker, &trigger);
}

// A socket the network closed fails as an I/O error, not a protocol one; treated as a server error,
// the dead client stays in its slot and every later run fails on it.
#[test]
#[ignore = "needs MSSQL_TEST_HOST, MSSQL_TEST_PORT and MSSQL_TEST_PASSWORD"]
fn a_closed_socket_drops_the_connection_and_a_failed_reopen_disconnects() {
    let (worker, trigger) = behind_proxy(Break::Close, live_server());

    send_query(&worker, "WAITFOR DELAY '00:00:05'; SELECT 1 AS one", false);
    break_and_expect_lost(&worker, &trigger);
}

// A lost read-only plan query still owes a plan-off and a rollback; sent on the broken client they
// fail too and bury the cause under their own errors. Closing the session undoes both.
#[test]
#[ignore = "needs MSSQL_TEST_HOST, MSSQL_TEST_PORT and MSSQL_TEST_PASSWORD"]
fn a_lost_read_only_plan_query_sends_no_plan_off_and_no_rollback() {
    let mut config = live_server();
    config.read_only = true;
    let (worker, trigger) = behind_proxy(Break::Header, config);

    // Silent until it ends: no row or plan is on its way when the broken header goes in.
    send_plan(
        &worker,
        "SELECT COUNT_BIG(*) AS n FROM sys.all_objects a CROSS JOIN sys.all_objects b \
         CROSS JOIN sys.all_objects c",
        true,
    );
    let message = break_and_expect_lost(&worker, &trigger);

    assert!(
        !message.contains("plan request") && !message.contains("rollback"),
        "the broken client was asked for more: {message}"
    );
}

/// A DB thread connected through `proxy`.
fn through(proxy: &KillableProxy) -> WorkerHandle {
    connected(ConnConfig {
        host: "127.0.0.1".to_owned(),
        port: proxy.port,
        ..live_server()
    })
}

/// Checks nothing arrives within [`SILENCE`]: a lost connection waits for the next command.
fn assert_silent(worker: &WorkerHandle, after: &str) {
    let next = worker.events.recv_timeout(SILENCE);
    assert!(
        matches!(next, Err(RecvTimeoutError::Timeout)),
        "something arrives after {after}: {next:?}"
    );
}

// A dropped network left the dead client in its slot, or closed the link: either way the user had
// to reconnect by hand, and a reopened connection landed in the login's default database.
#[test]
#[ignore = "needs MSSQL_TEST_HOST, MSSQL_TEST_PORT and MSSQL_TEST_PASSWORD"]
fn a_dropped_connection_reopens_on_the_next_run_in_the_database_it_was_in() {
    let mut proxy = KillableProxy::start();
    let worker = through(&proxy);
    assert!(matches!(
        use_database(&worker, "tempdb"),
        Event::ContextChanged(key) if key.database == "tempdb"
    ));

    proxy.kill();
    let failed = run_query(&worker, "SELECT 1 AS one");
    assert!(
        matches!(failed.last(), Some(Event::QueryFailed { message, .. }) if message.ends_with(LOST)),
        "the run on the dropped connection does not say it reconnects: {failed:?}"
    );
    assert_silent(&worker, "the lost run");

    proxy.revive();
    let events = run_query(&worker, "SELECT DB_NAME() AS db");
    assert!(
        matches!(&events[0], Event::Connected { .. }),
        "the UI is not told the connection reopened, so its tree stays stale: {events:?}"
    );
    assert!(
        matches!(&events[1], Event::ContextChanged(key) if key.database == "tempdb"),
        "the reopened connection is not back in tempdb: {events:?}"
    );
    assert!(
        matches!(events.last(), Some(Event::QueryDone { .. })),
        "the run after the network came back failed: {events:?}"
    );
    assert_eq!(chunk_of(&events, 0).cell(0, 0), Some("tempdb"));
}

// The explorer reads the catalog, whose failures come back as text: a dead socket found there stayed
// in the slot and failed every later command with "inconsistent state".
#[test]
#[ignore = "needs MSSQL_TEST_HOST, MSSQL_TEST_PORT and MSSQL_TEST_PASSWORD"]
fn a_dropped_connection_found_by_the_explorer_reopens_on_the_next_command() {
    let mut proxy = KillableProxy::start();
    let worker = through(&proxy);

    proxy.kill();
    let failed = explore(&worker, 1, &Node::Databases);
    assert!(
        matches!(&failed, Event::ExploreFailed { message, .. } if message.ends_with(LOST)),
        "the explorer does not find the connection lost: {failed:?}"
    );
    assert_silent(&worker, "the failed listing");

    proxy.revive();
    let events = run_query(&worker, "SELECT 1 AS one");
    assert!(
        matches!(events.first(), Some(Event::Connected { .. }))
            && matches!(events.last(), Some(Event::QueryDone { .. })),
        "the run after the network came back did not reopen the connection: {events:?}"
    );
}

/// Sends one `Health` and returns the message of the `HealthFailed` that answers it.
fn health_failure(worker: &WorkerHandle) -> String {
    worker.commands.send(Command::Health).unwrap();
    match worker.events.recv_timeout(QUERY_WITHIN).unwrap() {
        Event::HealthFailed(message) => message,
        other => panic!("the health poll answered {other:?}"),
    }
}

// An idle user's connection is found dead by the health poll first: a poll that left the dead
// client in its slot failed every later run, and one that reopened kept reconnecting, or closed the
// link, while the network was still down.
#[test]
#[ignore = "needs MSSQL_TEST_HOST, MSSQL_TEST_PORT and MSSQL_TEST_PASSWORD"]
fn a_health_poll_marks_a_dropped_connection_lost_without_reopening_it() {
    let mut proxy = KillableProxy::start();
    let worker = through(&proxy);

    proxy.kill();
    let found = health_failure(&worker);
    assert!(
        found.ends_with(LOST),
        "the poll does not find the connection lost: {found}"
    );
    assert_eq!(health_failure(&worker), HEALTH_LOST);
    assert_silent(&worker, "the polls");

    proxy.revive();
    let events = run_query(&worker, "SELECT 1 AS one");
    assert!(
        matches!(events.first(), Some(Event::Connected { .. }))
            && matches!(events.last(), Some(Event::QueryDone { .. })),
        "the run after the network came back did not reopen the connection: {events:?}"
    );
}

// A USE fails on its own path, not through the query: falling back to the open slot there kept the
// dead client, and every later run failed on it.
#[test]
#[ignore = "needs MSSQL_TEST_HOST, MSSQL_TEST_PORT and MSSQL_TEST_PASSWORD"]
fn a_database_switch_on_a_dropped_connection_marks_it_lost() {
    let mut proxy = KillableProxy::start();
    let worker = through(&proxy);

    proxy.kill();
    let failed = use_database(&worker, "tempdb");
    assert!(
        matches!(&failed, Event::UseFailed { message, .. } if message.ends_with(LOST)),
        "the switch does not find the connection lost: {failed:?}"
    );
    assert_silent(&worker, "the failed switch");

    proxy.revive();
    let events = run_query(&worker, "SELECT 1 AS one");
    assert!(
        matches!(events.first(), Some(Event::Connected { .. }))
            && matches!(events.last(), Some(Event::QueryDone { .. })),
        "the run after the network came back did not reopen the connection: {events:?}"
    );
}

// A link the user closed has to stay closed: a lost slot kept across Disconnect reconnected it on
// the next command behind the user's back.
#[test]
#[ignore = "needs MSSQL_TEST_HOST, MSSQL_TEST_PORT and MSSQL_TEST_PASSWORD"]
fn disconnecting_a_lost_connection_does_not_reopen_it() {
    let mut proxy = KillableProxy::start();
    let worker = through(&proxy);

    proxy.kill();
    run_query(&worker, "SELECT 1 AS one");
    worker.commands.send(Command::Disconnect).unwrap();
    assert!(matches!(
        worker.events.recv_timeout(QUERY_WITHIN).unwrap(),
        Event::Disconnected
    ));

    proxy.revive();
    let events = run_query(&worker, "SELECT 1 AS one");
    assert!(
        matches!(events.as_slice(), [Event::QueryFailed { message, .. }] if message == "not connected"),
        "the closed link reopened: {events:?}"
    );
}

/// The table the blocking test holds a row lock on.
const BLOCKING_TABLE: &str = "tempdb.dbo.osprey_live_blocking";
/// How often a diagnostic is run before the session it looks for is given up on.
const DIAGNOSTIC_TRIES: usize = 10;
/// How long to wait between two runs of a diagnostic.
const DIAGNOSTIC_PAUSE: Duration = Duration::from_millis(300);

/// The text of the bundled SQL Server diagnostic titled `title`.
fn diagnostic(title: &str) -> String {
    diag::load(Kind::Mssql, None)
        .into_iter()
        .find(|script| script.title == title)
        .map(|script| script.text)
        .unwrap_or_else(|| panic!("no bundled diagnostic titled {title}"))
}

/// The sessions the server holds for `login`, waiting up to [`SESSIONS_WITHIN`] for `wanted` of
/// them; a server that never gets there is named with what it does hold.
fn sessions_of(worker: &WorkerHandle, login: &str, wanted: usize) -> Vec<String> {
    let deadline = Instant::now() + SESSIONS_WITHIN;
    loop {
        let sessions = rows_of(&run_query(
            worker,
            &format!(
                "SELECT CAST(session_id AS varchar(20)) AS session_id FROM sys.dm_exec_sessions \
                 WHERE login_name = {}",
                sql_literal(login)
            ),
        ))
        .iter()
        .map(|row| value(row, "session_id").unwrap_or_default().to_owned())
        .collect::<Vec<_>>();
        if sessions.len() == wanted {
            return sessions;
        }
        assert!(
            Instant::now() < deadline,
            "{login} never held {wanted} session(s): {sessions:?}"
        );
        std::thread::sleep(SESSIONS_PAUSE);
    }
}

/// The session id the server gave `worker`'s connection.
fn spid_of(worker: &WorkerHandle) -> String {
    let events = run_query(worker, "SELECT @@SPID AS spid");
    chunk_of(&events, 0)
        .cell(0, 0)
        .expect("a session id")
        .to_owned()
}

/// The rows of the first set of `events`, each as (column name, cell) pairs; none when the query
/// returned no row.
fn rows_of(events: &[Event]) -> Vec<Vec<(String, Option<String>)>> {
    assert!(
        matches!(events.last(), Some(Event::QueryDone { .. })),
        "the diagnostic ran: {events:?}"
    );
    let Some(rows) = events.iter().find_map(|event| match event {
        Event::Rows {
            set_index: 0, rows, ..
        } => Some(rows),
        _ => None,
    }) else {
        return Vec::new();
    };
    (0..rows.row_count())
        .map(|row| {
            rows.columns()
                .iter()
                .enumerate()
                .map(|(col, meta)| (meta.name.clone(), rows.cell(row, col).map(str::to_owned)))
                .collect()
        })
        .collect()
}

/// The cell of `column` in `row`.
fn value<'a>(row: &'a [(String, Option<String>)], column: &str) -> Option<&'a str> {
    row.iter()
        .find(|(name, _)| name == column)
        .unwrap_or_else(|| panic!("no column {column} in {row:?}"))
        .1
        .as_deref()
}

/// Runs the diagnostic `script` on `worker` until a row of session `spid` shows up with `command`
/// (any command when None); its rows then.
fn run_until_listed(
    worker: &WorkerHandle,
    script: &str,
    spid: &str,
    command: Option<&str>,
) -> Vec<Vec<(String, Option<String>)>> {
    for _ in 0..DIAGNOSTIC_TRIES {
        let rows = rows_of(&run_query(worker, script));
        if rows.iter().any(|row| {
            value(row, "session") == Some(spid)
                && command.is_none_or(|command| value(row, "command") == Some(command))
        }) {
            return rows;
        }
        std::thread::sleep(DIAGNOSTIC_PAUSE);
    }
    panic!("session {spid} never showed up");
}

// Activity has to see the other sessions, with what they wait on, and mark the app's own: a
// script reading only its own request, or `is_me` on the wrong row, shows the DBA nothing useful.
// It runs on a read-only connection, as a diagnostic does on a read-only profile.
#[test]
#[ignore = "needs MSSQL_TEST_HOST, MSSQL_TEST_PORT and MSSQL_TEST_PASSWORD"]
fn activity_lists_a_waiting_session_and_marks_its_own() {
    let waiter = connected_worker();
    let waiter_spid = spid_of(&waiter);
    let reader = read_only_worker();
    let reader_spid = spid_of(&reader);
    send_query(&waiter, "WAITFOR DELAY '00:00:05'", false);

    let rows = run_until_listed(
        &reader,
        &diagnostic("Activity"),
        &waiter_spid,
        Some("WAITFOR"),
    );
    collect(&waiter, QUERY_WITHIN);

    let names: Vec<&str> = rows[0].iter().map(|(name, _)| name.as_str()).collect();
    assert_eq!(
        names,
        [
            "session",
            "login",
            "host",
            "program",
            "database",
            "status",
            "command",
            "wait_type",
            "wait_ms",
            "blocked_by",
            "cpu",
            "reads",
            "open_tx",
            "statement_text",
            "is_me",
        ]
    );
    let waiting = rows
        .iter()
        .find(|row| value(row, "session") == Some(waiter_spid.as_str()))
        .expect("the waiting session");
    assert_eq!(value(waiting, "wait_type"), Some("WAITFOR"));
    assert!(
        value(waiting, "statement_text").is_some_and(|text| text.contains("WAITFOR DELAY")),
        "{waiting:?}"
    );
    assert_eq!(value(waiting, "is_me"), Some("0"));
    let mine: Vec<Option<&str>> = rows
        .iter()
        .filter(|row| value(row, "is_me") == Some("1"))
        .map(|row| value(row, "session"))
        .collect();
    assert_eq!(mine, [Some(reader_spid.as_str())]);
}

// Blocking has to put the head blocker first and its waiter under it, indented: a head blocker
// that sleeps with its transaction open has no request, so without its input buffer the row that
// matters most says nothing about what it sent.
#[test]
#[ignore = "needs MSSQL_TEST_HOST, MSSQL_TEST_PORT and MSSQL_TEST_PASSWORD"]
fn blocking_puts_the_sleeping_head_blocker_first_and_its_waiter_under_it() {
    let holder = connected_worker();
    let holder_spid = spid_of(&holder);
    run_query(
        &holder,
        &format!(
            "IF OBJECT_ID('{BLOCKING_TABLE}') IS NULL \
             BEGIN CREATE TABLE {BLOCKING_TABLE} (id int); INSERT {BLOCKING_TABLE} VALUES (1); END"
        ),
    );
    let held = run_query(
        &holder,
        &format!("BEGIN TRAN; UPDATE {BLOCKING_TABLE} SET id = id + 1;"),
    );
    assert!(
        matches!(held.last(), Some(Event::QueryDone { .. })),
        "{held:?}"
    );
    let blocked = connected_worker();
    let blocked_spid = spid_of(&blocked);
    send_query(
        &blocked,
        &format!("SET LOCK_TIMEOUT 20000; SELECT id FROM {BLOCKING_TABLE}"),
        false,
    );

    let reader = read_only_worker();
    let rows = run_until_listed(&reader, &diagnostic("Blocking"), &blocked_spid, None);
    run_query(&holder, "ROLLBACK");
    collect(&blocked, QUERY_WITHIN);
    run_query(&holder, &format!("DROP TABLE {BLOCKING_TABLE}"));

    let head = &rows[0];
    assert_eq!(value(head, "chain"), Some(holder_spid.as_str()));
    assert_eq!(value(head, "blocked_by"), None);
    assert_eq!(value(head, "status"), Some("sleeping"));
    // the input buffer holds the last batch the session sent, here the worker's own context probe
    // after the UPDATE; the request-only text of a sleeping session is NULL.
    assert!(value(head, "statement_text").is_some(), "{head:?}");
    let waiter = rows
        .iter()
        .find(|row| value(row, "session") == Some(blocked_spid.as_str()))
        .expect("the blocked session");
    assert_eq!(
        value(waiter, "chain"),
        Some(format!("    {blocked_spid}").as_str())
    );
    assert_eq!(value(waiter, "blocked_by"), Some(holder_spid.as_str()));
}

/// The table the lock and open-transaction tests hold row locks on.
const LOCKS_TABLE: &str = "tempdb.dbo.osprey_live_locks";
/// How many rows `hold_row_lock` locks.
const LOCKED_ROWS: usize = 3;

/// The column names of the first row of `rows`.
fn column_names(rows: &[Vec<(String, Option<String>)>]) -> Vec<&str> {
    rows.first()
        .map(|row| row.iter().map(|(name, _)| name.as_str()).collect())
        .unwrap_or_default()
}

/// Opens a transaction on `holder` that holds row locks on all `LOCKED_ROWS` rows of `LOCKS_TABLE`.
fn hold_row_lock(holder: &WorkerHandle) {
    run_query(
        holder,
        &format!(
            "IF OBJECT_ID('{LOCKS_TABLE}') IS NULL \
             BEGIN CREATE TABLE {LOCKS_TABLE} (id int); \
             INSERT {LOCKS_TABLE} VALUES (1), (2), (3); END"
        ),
    );
    let held = run_query(
        holder,
        &format!("BEGIN TRAN; UPDATE {LOCKS_TABLE} SET id = id + 1;"),
    );
    assert!(
        matches!(held.last(), Some(Event::QueryDone { .. })),
        "{held:?}"
    );
}

// Locks has to list the WAIT row of a blocked session before the GRANT rows of the holder, name
// the object (of the current database), count the holder's row locks as one group and mark only
// the app's own session: a script ordered by session shows the holder first and the victim last,
// and one without GROUP BY lists a thousand rows for a thousand-row update.
#[test]
#[ignore = "needs MSSQL_TEST_HOST, MSSQL_TEST_PORT and MSSQL_TEST_PASSWORD"]
fn locks_list_the_waiting_request_first_and_group_the_holders_row_locks() {
    let holder = connected_worker();
    let holder_spid = spid_of(&holder);
    hold_row_lock(&holder);
    let blocked = connected_worker();
    let blocked_spid = spid_of(&blocked);
    send_query(
        &blocked,
        &format!("SET LOCK_TIMEOUT 20000; SELECT id FROM {LOCKS_TABLE}"),
        false,
    );

    let reader = read_only_worker();
    run_query(&reader, "USE tempdb");
    let script = diagnostic("Locks");
    let mut rows = Vec::new();
    for _ in 0..DIAGNOSTIC_TRIES {
        rows = rows_of(&run_query(&reader, &script));
        if rows
            .first()
            .is_some_and(|row| value(row, "status") == Some("WAIT"))
        {
            break;
        }
        std::thread::sleep(DIAGNOSTIC_PAUSE);
    }
    run_query(&holder, "ROLLBACK");
    collect(&blocked, QUERY_WITHIN);
    run_query(&holder, &format!("DROP TABLE {LOCKS_TABLE}"));

    assert_eq!(
        column_names(&rows),
        [
            "session",
            "database",
            "resource_type",
            "object",
            "index",
            "mode",
            "status",
            "locks",
            "is_me",
        ]
    );
    let first = &rows[0];
    assert_eq!(value(first, "status"), Some("WAIT"));
    assert_eq!(value(first, "session"), Some(blocked_spid.as_str()));
    assert_eq!(value(first, "object"), Some("osprey_live_locks"));
    assert_eq!(value(first, "is_me"), Some("0"));
    let row_locks = rows
        .iter()
        .find(|row| {
            value(row, "session") == Some(holder_spid.as_str())
                && value(row, "resource_type") == Some("RID")
                && value(row, "status") == Some("GRANT")
        })
        .expect("the holder's row locks");
    assert_eq!(value(row_locks, "mode"), Some("X"));
    assert_eq!(
        value(row_locks, "locks"),
        Some(LOCKED_ROWS.to_string().as_str())
    );
    assert!(
        rows.iter().any(|row| value(row, "is_me") == Some("1")),
        "the reader's own session is marked: {rows:?}"
    );
}

// Open transactions has to list a session that sleeps with its transaction open, with the
// database it wrote to, the log it holds, its age and its last statement, mark the app's own
// session, and give the log reuse wait of every database; a script joining only the session view
// misses the database and the log.
#[test]
#[ignore = "needs MSSQL_TEST_HOST, MSSQL_TEST_PORT and MSSQL_TEST_PASSWORD"]
fn open_transactions_list_a_sleeping_holder_and_mark_the_own_session() {
    let holder = connected_worker();
    let holder_spid = spid_of(&holder);
    hold_row_lock(&holder);
    let script = diagnostic("Open transactions");

    let reader = read_only_worker();
    let events = run_query(&reader, &script);
    let own = rows_of(&run_query(&holder, &script));
    run_query(&holder, "ROLLBACK");
    run_query(&holder, &format!("DROP TABLE {LOCKS_TABLE}"));

    let rows = rows_of(&events);
    assert_eq!(
        column_names(&rows),
        [
            "session",
            "login",
            "host",
            "database",
            "started",
            "age_s",
            "log_bytes",
            "sleeping",
            "last_statement",
            "is_me",
        ]
    );
    let in_tempdb = |rows: &'_ [Vec<(String, Option<String>)>]| {
        rows.iter()
            .find(|row| {
                value(row, "session") == Some(holder_spid.as_str())
                    && value(row, "database") == Some("tempdb")
            })
            .cloned()
            .expect("the holder's transaction in tempdb")
    };
    let held = in_tempdb(&rows);
    assert_eq!(value(&held, "sleeping"), Some("1"));
    assert_eq!(value(&held, "is_me"), Some("0"));
    assert!(
        value(&held, "log_bytes").is_some_and(|bytes| bytes != "0"),
        "{held:?}"
    );
    assert!(value(&held, "started").is_some(), "{held:?}");
    assert!(value(&held, "age_s").is_some(), "{held:?}");
    assert!(
        value(&held, "last_statement").is_some_and(|text| !text.is_empty()),
        "{held:?}"
    );
    assert_eq!(value(&in_tempdb(&own), "is_me"), Some("1"));

    let databases = events
        .iter()
        .find_map(|event| match event {
            Event::Rows {
                set_index: 1, rows, ..
            } => Some(rows),
            _ => None,
        })
        .expect("the log reuse wait per database");
    let names: Vec<_> = databases
        .columns()
        .iter()
        .map(|c| c.name.as_str())
        .collect();
    assert_eq!(names, ["database", "log_reuse_wait_desc"]);
    assert!(databases.row_count() >= 4, "master, tempdb, model, msdb");
    assert!(
        (0..databases.row_count()).all(|row| databases.cell(row, 1).is_some()),
        "every database has a log reuse wait"
    );
}

// Waits has to leave the benign waits out and rank by wait time: the idle `WAITFOR` of a quiet
// server tops the list otherwise and hides every wait that matters. The test makes sure the wait
// is in the server's counters, or the absence proves nothing.
#[test]
#[ignore = "needs MSSQL_TEST_HOST, MSSQL_TEST_PORT and MSSQL_TEST_PASSWORD"]
fn waits_leave_out_the_benign_waits_and_rank_by_wait_time() {
    let worker = read_only_worker();
    run_query(&worker, "WAITFOR DELAY '00:00:01'");
    let raw = rows_of(&run_query(
        &worker,
        "SELECT wait_type FROM sys.dm_os_wait_stats \
         WHERE wait_type IN ('WAITFOR', 'SLEEP_TASK') AND waiting_tasks_count > 0",
    ));
    assert!(
        raw.iter()
            .any(|row| value(row, "wait_type") == Some("WAITFOR")),
        "WAITFOR is in the counters: {raw:?}"
    );
    let rows = rows_of(&run_query(&worker, &diagnostic("Waits")));

    assert_eq!(
        column_names(&rows),
        [
            "wait_type",
            "waiting_tasks",
            "wait_ms",
            "signal_ms",
            "resource_ms",
            "avg_ms",
        ]
    );
    assert!(
        rows.iter()
            .all(|row| !matches!(value(row, "wait_type"), Some("SLEEP_TASK" | "WAITFOR"))),
        "{rows:?}"
    );
    let waited: Vec<f64> = rows
        .iter()
        .filter_map(|row| value(row, "wait_ms")?.parse().ok())
        .collect();
    assert_eq!(waited.len(), rows.len());
    assert!(
        waited.windows(2).all(|pair| pair[0] >= pair[1]),
        "{waited:?}"
    );
}

/// The table the missing-index test queries without an index.
const MISSING_TABLE: &str = "dbo.osprey_live_missing";
/// The scratch database of the missing-index test: the server records no misses for system databases.
const SCRATCH_DATABASE: &str = "osprey_live_missing_db";

// Missing indexes has to compose create_index from the equality column, then the inequality
// column, then INCLUDE, rank by the improvement measure and give the engine start: a swapped
// order builds an index the optimizer never asked for, and an empty result proves nothing, so the
// test seeds a miss.
#[test]
#[ignore = "needs MSSQL_TEST_HOST, MSSQL_TEST_PORT and MSSQL_TEST_PASSWORD"]
fn missing_indexes_compose_the_create_index_from_a_seeded_miss() {
    let worker = connected_worker();
    run_query(
        &worker,
        &format!(
            "IF DB_ID('{SCRATCH_DATABASE}') IS NOT NULL DROP DATABASE {SCRATCH_DATABASE}; \
             CREATE DATABASE {SCRATCH_DATABASE}"
        ),
    );
    run_query(&worker, &format!("USE {SCRATCH_DATABASE}"));
    run_query(
        &worker,
        &format!(
            "IF OBJECT_ID('{MISSING_TABLE}') IS NOT NULL DROP TABLE {MISSING_TABLE}; \
             CREATE TABLE {MISSING_TABLE} (id int, eq int, ineq int, payload int); \
             INSERT {MISSING_TABLE} SELECT TOP (20000) n, n % 100, n % 1000, n \
             FROM (SELECT ROW_NUMBER() OVER (ORDER BY (SELECT 1)) AS n \
                   FROM sys.all_objects a CROSS JOIN sys.all_objects b) AS numbers;"
        ),
    );
    let reader = read_only_worker();
    let script = diagnostic("Missing indexes");
    let mut mine = None;
    let mut rows = Vec::new();
    for _ in 0..DIAGNOSTIC_TRIES {
        run_query(
            &worker,
            &format!(
                "SELECT payload FROM {MISSING_TABLE} WHERE eq = 97 AND ineq > 990 AND EXISTS (SELECT 1 FROM sys.objects)"
            ),
        );
        rows = rows_of(&run_query(&reader, &script));
        mine = rows
            .iter()
            .find(|row| value(row, "table").is_some_and(|t| t.contains("osprey_live_missing")))
            .cloned();
        if mine.is_some() {
            break;
        }
        std::thread::sleep(DIAGNOSTIC_PAUSE);
    }
    run_query(&worker, "USE master");
    run_query(&worker, &format!("DROP DATABASE {SCRATCH_DATABASE}"));

    assert_eq!(
        column_names(&rows),
        [
            "table",
            "improvement",
            "seeks",
            "scans",
            "impact_pct",
            "equality_columns",
            "inequality_columns",
            "included_columns",
            "create_index",
            "engine_started",
        ]
    );
    let mine = mine.expect("the seeded miss is listed");
    assert_eq!(value(&mine, "equality_columns"), Some("[eq]"));
    assert_eq!(value(&mine, "inequality_columns"), Some("[ineq]"));
    assert_eq!(value(&mine, "included_columns"), Some("[payload]"));
    let create = value(&mine, "create_index").expect("a create_index");
    assert!(
        create.starts_with("CREATE INDEX [IX_missing_")
            && create.ends_with("osprey_live_missing] ([eq], [ineq]) INCLUDE ([payload])"),
        "{create}"
    );
    assert!(value(&mine, "engine_started").is_some());
    let improvements: Vec<f64> = rows
        .iter()
        .filter_map(|row| value(row, "improvement")?.parse().ok())
        .collect();
    assert_eq!(improvements.len(), rows.len());
    assert!(
        improvements.windows(2).all(|pair| pair[0] >= pair[1]),
        "{improvements:?}"
    );
    assert!(improvements.iter().all(|measure| *measure > 0.0));
}

// Index usage has to flag a written, never-read index as unused and exempt the primary key and a
// unique index; it also has to list an index that has no usage-stats row yet, as an untouched
// heap shows: an inner join drops never-used indexes, and a missing exemption tells the DBA to
// drop a constraint.
#[test]
#[ignore = "needs MSSQL_TEST_HOST, MSSQL_TEST_PORT and MSSQL_TEST_PASSWORD"]
fn index_usage_flags_a_written_never_read_index_and_exempts_keys_and_unique_indexes() {
    let worker = connected_worker();
    run_query(&worker, "USE tempdb");
    run_query(
        &worker,
        "IF OBJECT_ID('dbo.osprey_live_usage') IS NOT NULL DROP TABLE dbo.osprey_live_usage; \
         IF OBJECT_ID('dbo.osprey_live_heap') IS NOT NULL DROP TABLE dbo.osprey_live_heap; \
         CREATE TABLE dbo.osprey_live_usage (id int PRIMARY KEY, v int, w int); \
         CREATE INDEX ix_unread ON dbo.osprey_live_usage (v); \
         CREATE UNIQUE INDEX ux_unread ON dbo.osprey_live_usage (w); \
         CREATE TABLE dbo.osprey_live_heap (id int); \
         INSERT dbo.osprey_live_usage VALUES (1, 1, 1);",
    );
    let rows = rows_of(&run_query(&worker, &diagnostic("Index usage")));
    run_query(
        &worker,
        "DROP TABLE dbo.osprey_live_usage; DROP TABLE dbo.osprey_live_heap",
    );

    assert_eq!(
        column_names(&rows),
        [
            "schema",
            "table",
            "index",
            "type",
            "primary_key",
            "is_unique",
            "seeks",
            "scans",
            "lookups",
            "reads",
            "updates",
            "last_read",
            "unused",
        ]
    );
    let of = |table: &str, index: &str| {
        rows.iter()
            .find(|row| value(row, "table") == Some(table) && value(row, "index") == Some(index))
            .unwrap_or_else(|| panic!("no row for {table}.{index}"))
    };
    assert_eq!(
        value(of("osprey_live_usage", "ix_unread"), "unused"),
        Some("1")
    );
    assert_eq!(
        value(of("osprey_live_usage", "ux_unread"), "unused"),
        Some("0")
    );
    let key = rows
        .iter()
        .find(|row| {
            value(row, "table") == Some("osprey_live_usage")
                && value(row, "primary_key") == Some("1")
        })
        .expect("the primary key");
    assert_eq!(value(key, "unused"), Some("0"));
    let heap = of("osprey_live_heap", "HEAP");
    assert_eq!(value(heap, "unused"), Some("0"));
    assert_eq!(value(heap, "reads"), Some("0"));
}

// The details of the demo table are read from the server, not guessed: its identity column, its
// index, the key it has and the key a table has on it, and a row count that is there.
#[test]
#[ignore = "needs MSSQL_TEST_HOST, MSSQL_TEST_PORT and MSSQL_TEST_PASSWORD, and examples/seed_fixtures"]
fn the_details_of_demo_shop_orders_come_from_the_catalog() {
    let worker = connected_worker();

    let details = table_details(&worker, 4, "demo_shop", "sales", "orders").unwrap();

    let columns: Vec<_> = details.columns.iter().map(|c| c.name.as_str()).collect();
    assert_eq!(columns, ["id", "customer_id", "ordered_at", "status"]);
    assert!(details.columns[0].identity && !details.columns[1].identity);
    assert!(
        details
            .indexes
            .iter()
            .any(|index| index.name == "ix_orders_customer" && index.keys == ["customer_id"]),
        "indexes: {:?}",
        details.indexes
    );
    assert_eq!(details.references.len(), 1);
    assert_eq!(details.references[0].table, "sales.customers");
    assert_eq!(
        details.references[0].pairs,
        [("customer_id".to_owned(), "id".to_owned())]
    );
    assert!(
        details
            .referenced_by
            .iter()
            .any(|key| key.table == "sales.order_lines"),
        "referenced by: {:?}",
        details.referenced_by
    );
    assert!(details.size.rows.is_some_and(|rows| rows > 0));
    assert!(details.size.data_mb.is_some(), "sa may view database state");
}

// A composite key shown as one pair, or an included column shown as a key, misdescribes the table;
// a login without VIEW DATABASE STATE gets a row count and no sizes instead of an error.
#[test]
#[ignore = "needs MSSQL_TEST_HOST, MSSQL_TEST_PORT and MSSQL_TEST_PASSWORD"]
fn a_composite_key_keeps_every_pair_and_a_login_without_database_state_still_gets_a_row_count() {
    let worker = connected_worker();
    create_live_database(&worker);
    scratch_login(&worker, DETAILS_LOGIN);
    for sql in [
        "IF OBJECT_ID('dbo.d_child') IS NOT NULL BEGIN DROP TABLE dbo.d_child END",
        "IF OBJECT_ID('dbo.d_parent') IS NOT NULL BEGIN DROP TABLE dbo.d_parent END",
        "CREATE TABLE dbo.d_parent (a int not null, b int not null, PRIMARY KEY (a, b))",
        "CREATE TABLE dbo.d_child (x int not null, y int not null, z int null, \
         FOREIGN KEY (x, y) REFERENCES dbo.d_parent (a, b))",
        "CREATE INDEX ix_d_child ON dbo.d_child (x) INCLUDE (z)",
        "INSERT dbo.d_parent VALUES (1, 1), (2, 2)",
        &format!("IF USER_ID('{DETAILS_LOGIN}') IS NOT NULL BEGIN DROP USER [{DETAILS_LOGIN}] END"),
        &format!("CREATE USER [{DETAILS_LOGIN}] FOR LOGIN [{DETAILS_LOGIN}]"),
        &format!("GRANT SELECT ON dbo.d_parent TO [{DETAILS_LOGIN}]"),
    ] {
        let events = run_query(&worker, sql);
        assert!(
            matches!(events.last(), Some(Event::QueryDone { .. })),
            "could not prepare {sql}: {events:?}"
        );
    }

    let details = table_details(&worker, 1, LIVE_DATABASE, "dbo", "d_child").unwrap();
    assert_eq!(details.references.len(), 1, "{:?}", details.references);
    assert_eq!(
        details.references[0].pairs,
        [
            ("x".to_owned(), "a".to_owned()),
            ("y".to_owned(), "b".to_owned())
        ]
    );
    let index = details
        .indexes
        .iter()
        .find(|index| index.name == "ix_d_child")
        .unwrap();
    assert_eq!(
        (index.keys.as_slice(), index.includes.as_slice()),
        (["x".to_owned()].as_slice(), ["z".to_owned()].as_slice())
    );
    let parent = table_details(&worker, 2, LIVE_DATABASE, "dbo", "d_parent").unwrap();
    assert_eq!(parent.size.rows, Some(2));
    assert_eq!(parent.referenced_by[0].pairs.len(), 2);

    let mut config = live_server();
    config.user = DETAILS_LOGIN.to_owned();
    let limited = connected(config);
    let limited_details = table_details(&limited, 3, LIVE_DATABASE, "dbo", "d_parent").unwrap();
    assert_eq!(limited_details.size.rows, Some(2));
    assert_eq!(limited_details.size.data_mb, None);
    assert_eq!(limited_details.size.index_mb, None);
    drop(limited);
    run_query(&worker, &format!("DROP USER [{DETAILS_LOGIN}]"));
    drop_scratch_login(&worker, DETAILS_LOGIN);
}

// a disabled index, a filtered one and an included column are no way in: listing their column keeps
// the guard quiet about the scan it should warn for, and a columnstore it misses asks about the read
// that storage was chosen for.
#[test]
#[ignore = "needs MSSQL_TEST_HOST, MSSQL_TEST_PORT and MSSQL_TEST_PASSWORD"]
fn the_index_facts_leave_out_a_disabled_or_filtered_index_and_name_a_columnstore() {
    let worker = connected_worker();
    create_guard_database(&worker);

    let shaped = slow_facts(&worker, 1, GUARD_DATABASE, "dbo", "shaped");
    assert_eq!(
        shaped.leads.columns,
        ["a"],
        "the disabled index on b and the filtered index on c lead nothing"
    );
    assert!(!shaped.leads.columnstore, "a heap is not a columnstore");

    let stored = slow_facts(&worker, 2, GUARD_DATABASE, "dbo", "stored");
    assert!(
        stored.leads.columns.is_empty(),
        "a clustered columnstore has no leading key column: {:?}",
        stored.leads.columns
    );
    assert!(stored.leads.columnstore, "the columnstore is named");
}

// the guard's verdict comes down to two facts read from the server: how many rows the table holds
// and which columns an index leads with. Read either wrong and either every sort of a production
// table warns or none of them does.
#[test]
#[ignore = "needs MSSQL_TEST_HOST, MSSQL_TEST_PORT and MSSQL_TEST_PASSWORD"]
fn the_slow_guard_reads_the_rows_and_index_leads_of_a_two_million_row_table() {
    let worker = connected_worker();
    create_guard_database(&worker);

    let facts = slow_facts(&worker, 1, GUARD_DATABASE, "dbo", "big");

    assert_eq!(
        facts.rows,
        Some(GUARD_ROWS),
        "the count the threshold is compared with"
    );
    assert_eq!(
        facts.leads.columns,
        ["id"],
        "only the primary key leads an index"
    );
    assert!(
        !facts.leads.columnstore,
        "a rowstore table is not a columnstore one"
    );

    let mut sorted = TableQuery::new(GUARD_DATABASE, "dbo", "big");
    sorted.order = Some(("note".to_owned(), false));
    let asked = slow_reason(&sorted, facts.rows, &facts.leads, DEFAULT_SLOW_ROWS)
        .unwrap_or_else(|| panic!("a sort on an unindexed column of {GUARD_ROWS} rows is asked"));
    assert!(asked.contains("[note]"), "{asked}");
    assert!(asked.contains("2.0M rows"), "{asked}");

    sorted.order = Some(("id".to_owned(), false));
    assert_eq!(
        slow_reason(&sorted, facts.rows, &facts.leads, DEFAULT_SLOW_ROWS),
        None,
        "the sort the primary key serves runs unasked"
    );
}

// Following a key across schemas: the details name the schema of the table at the other end, and
// the query built from them finds exactly the row both columns of the composite key point at.
#[test]
#[ignore = "needs MSSQL_TEST_HOST, MSSQL_TEST_PORT and MSSQL_TEST_PASSWORD"]
fn a_composite_key_across_schemas_leads_to_the_one_row_it_points_at() {
    let worker = connected_worker();
    create_live_database(&worker);
    for sql in [
        "IF OBJECT_ID('fk_b.nav_child') IS NOT NULL BEGIN DROP TABLE fk_b.nav_child END",
        "IF OBJECT_ID('fk_a.nav_parent') IS NOT NULL BEGIN DROP TABLE fk_a.nav_parent END",
        "IF SCHEMA_ID('fk_a') IS NULL BEGIN EXEC('CREATE SCHEMA fk_a') END",
        "IF SCHEMA_ID('fk_b') IS NULL BEGIN EXEC('CREATE SCHEMA fk_b') END",
        "CREATE TABLE fk_a.nav_parent (a int not null, b int not null, label nvarchar(20) not null, \
         PRIMARY KEY (a, b))",
        "CREATE TABLE fk_b.nav_child (x int not null, y int not null, \
         FOREIGN KEY (x, y) REFERENCES fk_a.nav_parent (a, b))",
        "INSERT fk_a.nav_parent VALUES (1, 1, N'one-one'), (1, 2, N'one-two'), (2, 1, N'two-one')",
        "INSERT fk_b.nav_child VALUES (1, 2), (1, 2), (2, 1)",
    ] {
        let events = run_query(&worker, sql);
        assert!(
            matches!(events.last(), Some(Event::QueryDone { .. })),
            "could not prepare {sql}: {events:?}"
        );
    }

    let child = table_details(&worker, 1, LIVE_DATABASE, "fk_b", "nav_child").unwrap();
    let key = &child.references[0];
    assert_eq!(key.table, "fk_a.nav_parent");
    assert_eq!(
        key.pairs,
        [
            ("x".to_owned(), "a".to_owned()),
            ("y".to_owned(), "b".to_owned())
        ]
    );
    let (schema, table) = key.table.split_once('.').unwrap();
    let mut query = TableQuery::new(LIVE_DATABASE, schema, table);
    for ((_, there), value) in key.pairs.iter().zip(["1", "2"]) {
        query
            .filters
            .push(Filter::on_value(there, "int", Some(value), false));
    }
    let events = run_query(&worker, &query.sql().unwrap());
    let rows = chunk_of(&events, 0);
    assert_eq!(
        rows.row_count(),
        1,
        "both columns of the key narrow the rows"
    );
    assert_eq!(rows.cell(0, 2), Some("one-two"));

    let parent = table_details(&worker, 2, LIVE_DATABASE, "fk_a", "nav_parent").unwrap();
    let back = &parent.referenced_by[0];
    assert_eq!(back.table, "fk_b.nav_child");
    assert_eq!(
        back.pairs,
        [
            ("a".to_owned(), "x".to_owned()),
            ("b".to_owned(), "y".to_owned())
        ]
    );
    let (schema, table) = back.table.split_once('.').unwrap();
    let mut reverse = TableQuery::new(LIVE_DATABASE, schema, table);
    for ((_, there), value) in back.pairs.iter().zip(["1", "2"]) {
        reverse
            .filters
            .push(Filter::on_value(there, "int", Some(value), false));
    }
    let events = run_query(&worker, &reverse.sql().unwrap());
    assert_eq!(
        chunk_of(&events, 0).row_count(),
        2,
        "two child rows point at the parent (1, 2)"
    );
    run_query(&worker, "DROP TABLE fk_b.nav_child");
    run_query(&worker, "DROP TABLE fk_a.nav_parent");
}

/// The databases the script test builds a table in and recreates it in.
const SCRIPT_SOURCE: &str = "osprey_live_script_src";
const SCRIPT_COPY: &str = "osprey_live_script_copy";

/// The script `kind` of `[schema].[name]` in `database`, generated from what the server declares.
fn script_of(
    worker: &WorkerHandle,
    request_id: u64,
    kind: ScriptAs,
    database: &str,
    name: &str,
) -> String {
    let subject = script_subject(worker, request_id, database, name);
    script(kind, database, &subject).unwrap()
}

/// What a script of `[dbo].[name]` in `database` is generated from.
fn script_subject(
    worker: &WorkerHandle,
    request_id: u64,
    database: &str,
    name: &str,
) -> ScriptSubject {
    worker
        .commands
        .send(Command::ScriptSubject {
            request_id,
            database: database.to_owned(),
            schema: "dbo".to_owned(),
            object: name.to_owned(),
        })
        .unwrap();
    match worker.events.recv_timeout(QUERY_WITHIN).unwrap() {
        Event::ScriptSubject {
            request_id: id,
            subject,
        } => {
            assert_eq!(id, request_id, "answered under another request id");
            *subject
        }
        other => panic!("expected ScriptSubject, got {other:?}"),
    }
}

// A CREATE script that loses the key, a default, a foreign key or the identity is not a recreation
// of the table; running the generated script on an empty database must give back the same table.
#[test]
#[ignore = "needs MSSQL_TEST_HOST, MSSQL_TEST_PORT and MSSQL_TEST_PASSWORD"]
fn create_script_recreates_a_table_on_an_empty_database() {
    let worker = connected_worker();
    for database in [SCRIPT_SOURCE, SCRIPT_COPY] {
        for sql in [
            format!(
                "IF DB_ID('{database}') IS NOT NULL BEGIN \
                 ALTER DATABASE {database} SET SINGLE_USER WITH ROLLBACK IMMEDIATE; \
                 DROP DATABASE {database} END"
            ),
            format!("CREATE DATABASE {database}"),
        ] {
            let events = run_query(&worker, &sql);
            assert!(
                matches!(events.last(), Some(Event::QueryDone { .. })),
                "{sql}: {events:?}"
            );
        }
    }
    use_database(&worker, SCRIPT_SOURCE);
    for sql in [
        "CREATE TABLE dbo.script_customer (\
           id int IDENTITY(5,2) NOT NULL, \
           name nvarchar(40) NOT NULL CONSTRAINT DF_script_customer_name DEFAULT (N'anon'), \
           CONSTRAINT PK_script_customer PRIMARY KEY CLUSTERED (id))",
        "CREATE TABLE dbo.script_order (\
           id int IDENTITY(1,1) NOT NULL, \
           customer_id int NULL, \
           qty int NOT NULL, \
           price decimal(18,2) NOT NULL, \
           fixed nchar(10) NULL, wide varchar(max) NULL, raw varbinary(16) NULL, tm time(3) NULL, \
           total AS (qty * price) PERSISTED, \
           created datetime2(3) NOT NULL CONSTRAINT DF_script_order_created DEFAULT (sysutcdatetime()), \
           CONSTRAINT PK_script_order PRIMARY KEY NONCLUSTERED (id), \
           CONSTRAINT FK_script_order_customer FOREIGN KEY (customer_id) \
             REFERENCES dbo.script_customer (id) ON DELETE SET NULL)",
        "CREATE TABLE dbo.script_pair (a int NOT NULL, b int NOT NULL, \
           CONSTRAINT PK_script_pair PRIMARY KEY (a, b))",
        "CREATE TABLE dbo.script_pair_child (a int NOT NULL, b int NOT NULL, \
           CONSTRAINT FK_script_pair_child FOREIGN KEY (a, b) REFERENCES dbo.script_pair (a, b) \
           ON UPDATE CASCADE)",
        "EXEC('CREATE PROCEDURE dbo.script_place @customer_id int, @note nvarchar(max) = NULL, \
           @order_id int OUTPUT AS SELECT 1')",
    ] {
        let events = run_query(&worker, sql);
        assert!(
            matches!(events.last(), Some(Event::QueryDone { .. })),
            "{sql}: {events:?}"
        );
    }

    let customer = script_of(
        &worker,
        1,
        ScriptAs::Create,
        SCRIPT_SOURCE,
        "script_customer",
    );
    let order = script_of(&worker, 2, ScriptAs::Create, SCRIPT_SOURCE, "script_order");
    let pair = script_of(&worker, 7, ScriptAs::Create, SCRIPT_SOURCE, "script_pair");
    let child = script_of(
        &worker,
        8,
        ScriptAs::Create,
        SCRIPT_SOURCE,
        "script_pair_child",
    );
    use_database(&worker, SCRIPT_COPY);
    for sql in [&customer, &order, &pair, &child] {
        let events = run_query(&worker, sql);
        assert!(
            matches!(events.last(), Some(Event::QueryDone { .. })),
            "{sql}: {events:?}"
        );
    }
    for (id, name) in [
        (3, "script_customer"),
        (4, "script_order"),
        (9, "script_pair"),
        (10, "script_pair_child"),
    ] {
        assert_eq!(
            script_subject(&worker, id, SCRIPT_COPY, name),
            script_subject(&worker, id + 10, SCRIPT_SOURCE, name),
            "{name} came back different"
        );
    }

    // The round trip alone would pass if both sides lost the same thing.
    let ScriptSubject::Table {
        columns,
        primary_key,
        ..
    } = script_subject(&worker, 20, SCRIPT_SOURCE, "script_customer")
    else {
        panic!("a table");
    };
    assert_eq!(columns[0].identity, Some(("5".to_owned(), "2".to_owned())));
    assert_eq!(
        columns[1].default,
        Some(("DF_script_customer_name".to_owned(), "(N'anon')".to_owned()))
    );
    assert_eq!(
        primary_key.map(|key| key.kind),
        Some("CLUSTERED".to_owned())
    );
    let ScriptSubject::Table {
        columns,
        foreign_keys,
        ..
    } = script_subject(&worker, 21, SCRIPT_SOURCE, "script_order")
    else {
        panic!("a table");
    };
    let types: Vec<&str> = columns[4..8].iter().map(|c| c.type_name.as_str()).collect();
    assert_eq!(
        types,
        ["nchar(10)", "varchar(max)", "varbinary(16)", "time(3)"]
    );
    assert_eq!(foreign_keys[0].on_delete, "SET_NULL");

    let insert = script_of(&worker, 5, ScriptAs::Insert, SCRIPT_SOURCE, "script_order");
    assert!(
        insert.contains("([customer_id], [qty], [price], [fixed]"),
        "{insert}"
    );
    assert!(
        !insert.contains("[id]") && !insert.contains("[total]"),
        "{insert}"
    );
    assert!(
        !insert.contains("<id,") && !insert.contains("<total,"),
        "{insert}"
    );
    let exec = script_of(&worker, 6, ScriptAs::Exec, SCRIPT_SOURCE, "script_place");
    for part in [
        "@customer_id = NULL, -- int",
        "@note = NULL, -- nvarchar(max)",
        "@order_id = NULL OUTPUT; -- int, output",
    ] {
        assert!(exec.contains(part), "{part}: {exec}");
    }

    use_database(&worker, "master");
    for database in [SCRIPT_SOURCE, SCRIPT_COPY] {
        run_query(&worker, &format!("DROP DATABASE {database}"));
    }
}

/// Runs `setup`, then `batch`, on one raw tiberius connection, and names every item `batch`
/// streams, ending with how the stream ended.
fn stream_items(setup: &str, batch: &str) -> Vec<String> {
    use futures_util::TryStreamExt;
    use tiberius::{Client, ColumnData, QueryItem};
    use tokio_util::compat::TokioAsyncWriteCompatExt;

    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap();
    runtime.block_on(async {
        let config = live_server().to_tiberius();
        let tcp = tokio::net::TcpStream::connect(config.get_addr())
            .await
            .unwrap();
        let mut client = Client::connect(config, tcp.compat_write()).await.unwrap();
        client
            .simple_query(setup)
            .await
            .unwrap()
            .into_results()
            .await
            .unwrap();

        let mut stream = client.simple_query(batch).await.unwrap();
        let mut items = Vec::new();
        loop {
            match stream.try_next().await {
                Ok(Some(QueryItem::Metadata(_))) => items.push("metadata".to_owned()),
                Ok(Some(QueryItem::Row(row))) => {
                    let cells: Vec<String> = row
                        .cells()
                        .map(|(_, data)| match data {
                            ColumnData::I32(Some(value)) => value.to_string(),
                            other => format!("{other:?}"),
                        })
                        .collect();
                    items.push(format!("row {}", cells.join(",")));
                }
                Ok(Some(QueryItem::Info(info))) => items.push(format!("info {}", info.message())),
                Ok(Some(QueryItem::RowCount(rows))) => items.push(format!("count {rows}")),
                Ok(Some(QueryItem::Error(error))) => {
                    items.push(format!("error {}", error.message()));
                }
                Ok(None) => {
                    items.push("end".to_owned());
                    break;
                }
                Err(tiberius::error::Error::Server(error)) => {
                    items.push(format!("failed {}", error.message()));
                    break;
                }
                Err(other) => panic!("{other}"),
            }
        }
        items
    })
}

// Catches a driver that skips PRINT output or DONE counts, or reorders them around the rows.
#[test]
#[ignore = "needs MSSQL_TEST_HOST, MSSQL_TEST_PORT and MSSQL_TEST_PASSWORD"]
fn a_batch_streams_its_messages_rows_and_counts_in_order() {
    let items = stream_items(
        "CREATE TABLE #counted (n int); INSERT INTO #counted VALUES (1), (2), (3);",
        "PRINT 'hello'; SELECT 1; UPDATE #counted SET n = n + 1;",
    );

    assert_eq!(
        items,
        [
            "info hello",
            "metadata",
            "row 1",
            "count 1",
            "count 3",
            "end"
        ]
    );
}

// Catches a driver that drops the counts a procedure reports through DONEINPROC, or counts its
// statements twice through the DONEPROC that ends it.
#[test]
#[ignore = "needs MSSQL_TEST_HOST, MSSQL_TEST_PORT and MSSQL_TEST_PASSWORD"]
fn a_procedure_reports_each_count_once() {
    let items = stream_items(
        "CREATE TABLE #counted (n int); INSERT INTO #counted VALUES (1), (2), (3); \
         EXEC('CREATE PROCEDURE #bump AS UPDATE #counted SET n = n + 1;');",
        "EXEC #bump;",
    );

    assert_eq!(items, ["count 3", "end"]);
}

// Catches a driver that keeps only the first error of a batch.
#[test]
#[ignore = "needs MSSQL_TEST_HOST, MSSQL_TEST_PORT and MSSQL_TEST_PASSWORD"]
fn a_batch_reports_every_error() {
    let items = stream_items(
        "SELECT 1;",
        "RAISERROR('first', 16, 1); RAISERROR('second', 16, 1);",
    );

    assert_eq!(items, ["error first", "error second", "failed first"]);
}

// Schema compare reads the source of a view and the column lines of a table in one query: a
// STRING_AGG over 8 000 bytes fails unless cast to max, and a table must carry its column types.
#[test]
#[ignore = "needs MSSQL_TEST_HOST, MSSQL_TEST_PORT and MSSQL_TEST_PASSWORD"]
fn schema_read_returns_view_source_and_table_columns() {
    let worker = connected_worker();
    create_live_database(&worker);
    create_live_view(&worker);
    let wide: Vec<String> = (0..300)
        .map(|n| format!("c_{n:03}_with_a_long_name_to_pass_8000_bytes int null"))
        .collect();
    for sql in [
        "IF OBJECT_ID('dbo.wide') IS NOT NULL BEGIN DROP TABLE dbo.wide END".to_owned(),
        format!("CREATE TABLE dbo.wide ({})", wide.join(", ")),
    ] {
        let events = run_query(&worker, &sql);
        assert!(
            matches!(events.last(), Some(Event::QueryDone { .. })),
            "dbo.wide could not be prepared: {events:?}"
        );
    }

    worker
        .commands
        .send(Command::ReadSchema {
            request_id: 9,
            database: LIVE_DATABASE.to_owned(),
        })
        .unwrap();
    let event = worker.events.recv_timeout(QUERY_WITHIN).unwrap();

    let Event::Schema {
        request_id,
        objects,
    } = event
    else {
        panic!("the schema was not read: {event:?}");
    };
    assert_eq!(request_id, 9);
    let find = |name: &str| objects.iter().find(|object| object.name == name).unwrap();
    assert!(find("v").text.contains("FROM dbo.t"));
    assert_eq!(
        find("t").text,
        "[id] INT NOT NULL\n[name] NVARCHAR(50) NULL"
    );
    assert_eq!(find("wide").text.lines().count(), 300);
}

/// The names of the columns of the first result set of `events`.
fn column_list(events: &[Event]) -> Vec<String> {
    columns_of(events, 0)
        .iter()
        .map(|column| column.name.clone())
        .collect()
}

// The second batch of scripts has to run through the read-only gate and name the columns the card
// lists: a T-SQL typo or a dropped column fails only on a live server. The Agent and Query Store
// views may hold no rows there, so the columns come from the result header; every script is
// judged, so one typo does not hide the other six.
#[test]
#[ignore = "needs MSSQL_TEST_HOST, MSSQL_TEST_PORT and MSSQL_TEST_PASSWORD"]
fn the_second_batch_of_diagnostics_runs_read_only_and_names_its_columns() {
    let worker = read_only_worker();
    let cases: [(&str, &[&str]); 7] = [
        (
            "Top queries by CPU",
            &[
                "query_hash",
                "executions",
                "total_cpu_ms",
                "avg_cpu_ms",
                "avg_elapsed_ms",
                "total_reads",
                "avg_reads",
                "creation_time",
                "last_execution_time",
                "database",
                "statement",
            ],
        ),
        (
            "Top queries by reads",
            &[
                "query_hash",
                "executions",
                "total_cpu_ms",
                "avg_cpu_ms",
                "total_reads",
                "avg_reads",
                "creation_time",
                "statement",
            ],
        ),
        (
            "Database properties",
            &[
                "database",
                "compatibility",
                "recovery_model",
                "collation",
                "rcsi",
                "query_store",
                "files",
                "files_growth",
                "last_full_backup",
                "full_age_hours",
                "last_diff_backup",
                "diff_age_hours",
                "last_log_backup",
                "log_age_hours",
            ],
        ),
        (
            "Query Store top consumers",
            &[
                "status",
                "query_id",
                "plan_id",
                "executions",
                "avg_cpu_ms",
                "avg_duration_ms",
                "avg_reads",
                "forced",
                "statement",
            ],
        ),
        (
            "Query Store regressed queries",
            &[
                "status",
                "query_id",
                "recent_executions",
                "history_executions",
                "recent_avg_ms",
                "history_avg_ms",
                "ratio",
                "statement",
            ],
        ),
        (
            "Agent jobs",
            &[
                "job",
                "enabled",
                "last_outcome",
                "last_run",
                "last_duration_s",
                "next_run",
                "running_now",
            ],
        ),
        (
            "Deadlocks",
            &[
                "time",
                "victim_process",
                "victim_login",
                "victim_statement",
                "deadlock_xml",
            ],
        ),
    ];
    let mut failures = Vec::new();
    for (title, expected) in cases {
        let events = run_query(&worker, &diagnostic(title));
        if !matches!(events.last(), Some(Event::QueryDone { .. })) {
            failures.push(format!("{title}: {events:?}"));
            continue;
        }
        let names = column_list(&events);
        for column in expected {
            if !names.iter().any(|name| name == column) {
                failures.push(format!("{title} lacks {column}: {names:?}"));
            }
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

// A database that was never backed up has to show `n/a` in every backup column: a NULL or empty
// cell reads as a missing value rather than "no backup".
#[test]
#[ignore = "needs MSSQL_TEST_HOST, MSSQL_TEST_PORT and MSSQL_TEST_PASSWORD"]
fn a_database_without_backups_shows_n_a_in_the_backup_columns() {
    let worker = read_only_worker();
    let rows = rows_of(&run_query(&worker, &diagnostic("Database properties")));
    let tempdb = rows
        .iter()
        .find(|row| value(row, "database") == Some("tempdb"))
        .expect("a row for tempdb");
    for column in [
        "last_full_backup",
        "full_age_hours",
        "last_diff_backup",
        "diff_age_hours",
        "last_log_backup",
        "log_age_hours",
    ] {
        assert_eq!(value(tempdb, column), Some("n/a"), "{column}");
    }
}

// Each top-queries script has to rank by its own measure and give one row per query_hash: a copied
// ORDER BY or a missing group shows the same statement twice or ranks reads by CPU. The test runs
// distinct statements first so the plan cache holds something to rank.
#[test]
#[ignore = "needs MSSQL_TEST_HOST, MSSQL_TEST_PORT and MSSQL_TEST_PASSWORD"]
fn top_queries_rank_by_their_own_measure_with_one_row_per_query_hash() {
    let worker = read_only_worker();
    for n in 0..5 {
        run_query(
            &worker,
            &format!(
                "SELECT COUNT(*) AS c{n} FROM sys.all_objects AS a CROSS JOIN sys.all_columns AS b"
            ),
        );
    }
    for (title, measure) in [
        ("Top queries by CPU", "total_cpu_ms"),
        ("Top queries by reads", "total_reads"),
    ] {
        let rows = rows_of(&run_query(&worker, &diagnostic(title)));
        assert!(!rows.is_empty(), "{title}: the plan cache is empty");
        let measured: Vec<f64> = rows
            .iter()
            .filter_map(|row| value(row, measure)?.parse().ok())
            .collect();
        assert_eq!(measured.len(), rows.len(), "{title}");
        assert!(
            measured.windows(2).all(|pair| pair[0] >= pair[1]),
            "{title}: {measured:?}"
        );
        let mut hashes: Vec<Option<&str>> =
            rows.iter().map(|row| value(row, "query_hash")).collect();
        hashes.sort_unstable();
        hashes.dedup();
        assert_eq!(hashes.len(), rows.len(), "{title}: a hash is listed twice");
    }
}

/// The statement the top-queries statement-text test looks for.
const TOP_QUERY_STATEMENT: &str = "SELECT 'tq_statement_marker' AS m, COUNT(*) AS c FROM sys.all_objects AS a CROSS JOIN sys.all_columns AS b";

// The statement text has to be cut from the batch the offsets belong to: offsets of one plan applied
// to another plan's batch of the same query_hash show a garbled or foreign statement. The same
// statement runs alone, behind a lead-in and before a trailer, so its plans have different batches
// and offsets. Plans of earlier runs are freed first: which batch a wrong pairing picks depends on
// the cached sql_handles, and these three leave the lead-in batch, the one with the largest offsets,
// without the largest handle.
#[test]
#[ignore = "needs MSSQL_TEST_HOST, MSSQL_TEST_PORT and MSSQL_TEST_PASSWORD"]
fn top_queries_show_the_statement_of_their_query_hash() {
    let freed = run_query(
        &connected_worker(),
        "DECLARE @free nvarchar(max) = (SELECT STRING_AGG(CONVERT(nvarchar(max), \
         'DBCC FREEPROCCACHE(' + CONVERT(varchar(130), p.plan_handle, 1) + ') WITH NO_INFOMSGS;'), ' ') \
         FROM (SELECT DISTINCT s.plan_handle FROM sys.dm_exec_query_stats AS s \
         CROSS APPLY sys.dm_exec_sql_text(s.sql_handle) AS t \
         WHERE CHARINDEX('tq_statement' + '_marker', t.text) > 0) AS p); \
         EXEC (@free);",
    );
    assert!(
        matches!(freed.last(), Some(Event::QueryDone { .. })),
        "{freed:?}"
    );
    let worker = read_only_worker();
    for _ in 0..3 {
        for batch in [
            TOP_QUERY_STATEMENT.to_owned(),
            format!("SELECT 1 AS lead_in;\n{TOP_QUERY_STATEMENT}"),
            format!("{TOP_QUERY_STATEMENT};\nSELECT 2 AS trailer;"),
        ] {
            rows_of(&run_query(&worker, &batch));
        }
    }
    let hashes = rows_of(&run_query(
        &worker,
        "SELECT DISTINCT CONVERT(varchar(18), s.query_hash, 1) AS query_hash \
         FROM sys.dm_exec_query_stats AS s CROSS APPLY sys.dm_exec_sql_text(s.sql_handle) AS t \
         WHERE CHARINDEX('tq_statement' + '_marker', SUBSTRING(t.text, s.statement_start_offset / 2 + 1, \
         (CASE WHEN s.statement_end_offset = -1 THEN DATALENGTH(t.text) ELSE s.statement_end_offset END \
         - s.statement_start_offset) / 2 + 1)) > 0",
    ));
    assert_eq!(hashes.len(), 1, "{hashes:?}");
    let hash = value(&hashes[0], "query_hash").expect("a query_hash");
    for title in ["Top queries by CPU", "Top queries by reads"] {
        let rows = rows_of(&run_query(&worker, &diagnostic(title)));
        let row = rows
            .iter()
            .find(|row| value(row, "query_hash") == Some(hash))
            .unwrap_or_else(|| panic!("{title}: {hash} not listed"));
        let statement = value(row, "statement").map(|text| text.trim().trim_end_matches(';'));
        assert_eq!(statement, Some(TOP_QUERY_STATEMENT), "{title}");
    }
}

// With Query Store off the two scripts have to answer with one row saying so: an empty grid reads
// as "no regressions" on a database that records nothing.
#[test]
#[ignore = "needs MSSQL_TEST_HOST, MSSQL_TEST_PORT and MSSQL_TEST_PASSWORD"]
fn query_store_scripts_say_so_in_one_row_when_query_store_is_off() {
    let worker = read_only_worker();
    let off = rows_of(&run_query(
        &worker,
        "SELECT name FROM sys.databases WHERE is_query_store_on = 0 AND name = 'master'",
    ));
    assert_eq!(off.len(), 1, "Query Store is on in master");
    let used = run_query(&worker, "USE master");
    assert!(
        matches!(used.last(), Some(Event::QueryDone { .. })),
        "{used:?}"
    );
    for title in ["Query Store top consumers", "Query Store regressed queries"] {
        let rows = rows_of(&run_query(&worker, &diagnostic(title)));
        assert_eq!(rows.len(), 1, "{title}: {rows:?}");
        assert_eq!(
            value(&rows[0], "status"),
            Some("Query Store is off in master"),
            "{title}"
        );
    }
}

/// The scratch database of the Query Store test.
const QUERY_STORE_DATABASE: &str = "osprey_live_qs";

// With Query Store on, the scripts must not claim it is off and the top script has to list what ran:
// an inverted `actual_state > 0` says "off" on every database that records. The statements run
// here are rerun and flushed until the store, which turns on asynchronously, has captured them.
#[test]
#[ignore = "needs MSSQL_TEST_HOST, MSSQL_TEST_PORT and MSSQL_TEST_PASSWORD"]
fn query_store_scripts_list_what_ran_when_query_store_is_on() {
    let worker = connected_worker();
    run_query(
        &worker,
        &format!(
            "IF DB_ID('{QUERY_STORE_DATABASE}') IS NOT NULL BEGIN \
             ALTER DATABASE [{QUERY_STORE_DATABASE}] SET SINGLE_USER WITH ROLLBACK IMMEDIATE; \
             DROP DATABASE [{QUERY_STORE_DATABASE}] END; \
             CREATE DATABASE [{QUERY_STORE_DATABASE}]"
        ),
    );
    run_query(
        &worker,
        &format!(
            "ALTER DATABASE [{QUERY_STORE_DATABASE}] SET QUERY_STORE = ON \
             (OPERATION_MODE = READ_WRITE, QUERY_CAPTURE_MODE = ALL, DATA_FLUSH_INTERVAL_SECONDS = 60)"
        ),
    );
    run_query(&worker, &format!("USE [{QUERY_STORE_DATABASE}]"));
    run_query(
        &worker,
        "CREATE TABLE dbo.t (id int); INSERT dbo.t VALUES (1)",
    );
    let lists_marker = |rows: &[Vec<(String, Option<String>)>]| {
        rows.iter().any(|row| {
            value(row, "status") == Some("ok")
                && value(row, "statement").is_some_and(|text| text.contains("qs_marker"))
        })
    };
    let mut top = Vec::new();
    for _ in 0..DIAGNOSTIC_TRIES {
        run_query(&worker, "SELECT id AS qs_marker FROM dbo.t");
        run_query(&worker, "EXEC sp_query_store_flush_db");
        top = rows_of(&run_query(
            &worker,
            &diagnostic("Query Store top consumers"),
        ));
        if lists_marker(&top) {
            break;
        }
        std::thread::sleep(DIAGNOSTIC_PAUSE);
    }
    let regressed = rows_of(&run_query(
        &worker,
        &diagnostic("Query Store regressed queries"),
    ));
    run_query(&worker, "USE master");
    run_query(
        &worker,
        &format!(
            "ALTER DATABASE [{QUERY_STORE_DATABASE}] SET SINGLE_USER WITH ROLLBACK IMMEDIATE; \
             DROP DATABASE [{QUERY_STORE_DATABASE}]"
        ),
    );

    assert!(lists_marker(&top), "{top:?}");
    assert!(
        regressed
            .iter()
            .all(|row| value(row, "status") == Some("ok")),
        "{regressed:?}"
    );
}

// Every row of Deadlocks has to carry a deadlock report: the script reads the whole system_health
// file, and a lost `xml_deadlock_report` filter lists every other event as a deadlock. The server
// may hold none, so the check is on the rows there are.
#[test]
#[ignore = "needs MSSQL_TEST_HOST, MSSQL_TEST_PORT and MSSQL_TEST_PASSWORD"]
fn every_row_of_deadlocks_carries_a_deadlock_report() {
    let worker = read_only_worker();
    let rows = rows_of(&run_query(&worker, &diagnostic("Deadlocks")));
    for row in &rows {
        assert!(
            value(row, "deadlock_xml").is_some_and(|xml| xml.contains("<deadlock")),
            "{row:?}"
        );
    }
}

// A run that asks for statistics gets the server's IO lines as messages, and the next plain run on
// the same connection gets none: the setting must not outlive its run.
#[test]
#[ignore = "needs MSSQL_TEST_HOST, MSSQL_TEST_PORT and MSSQL_TEST_PASSWORD"]
fn statistics_run_reports_messages_and_leaves_no_setting_behind() {
    let worker = connected_worker();
    worker
        .commands
        .send(Command::Execute {
            query_id: 1,
            sql: "SELECT COUNT(*) FROM sys.objects".to_owned(),
            allow_write: false,
            statistics: true,
        })
        .unwrap();
    let events = collect(&worker, QUERY_WITHIN);
    let lines = events
        .iter()
        .find_map(|event| match event {
            Event::Messages { lines, .. } => Some(lines),
            _ => None,
        })
        .unwrap_or_else(|| panic!("no Messages event: {events:?}"));
    assert!(lines.iter().any(|line| line.contains("Execution Times")));

    let plain = run_query(&worker, "SELECT COUNT(*) FROM sys.objects");
    assert!(
        plain
            .iter()
            .all(|event| !matches!(event, Event::Messages { .. })),
        "{plain:?}"
    );
}

// The cancel of a query on a half-open connection has to be reported at once: the connection it
// reopens runs through the same dead path, and a cancel that waited for that reopen answered only
// when the connect timed out.
#[test]
#[ignore = "needs MSSQL_TEST_HOST, MSSQL_TEST_PORT and MSSQL_TEST_PASSWORD"]
fn a_cancel_on_a_half_open_connection_is_reported_within_a_second() {
    let (worker, stall) = behind_half_open_proxy(false);
    stall.store(true, Ordering::Relaxed);

    send_query(&worker, "SELECT 1 AS one", false);
    let (events, took) = cancel_and_collect(&worker);

    assert!(
        matches!(events.last(), Some(Event::QueryFailed { message, .. }) if message == "cancelled"),
        "the cancel did not end a query on a half-open connection: {events:?}"
    );
    assert!(
        took < Duration::from_secs(1),
        "the cancel took {took:?} on a half-open connection"
    );
}

// The backstop transaction of a read-only connection opens before the script goes out; a wait on it
// that ignored the cancel flag held the app until the connection timed out.
#[test]
#[ignore = "needs MSSQL_TEST_HOST, MSSQL_TEST_PORT and MSSQL_TEST_PASSWORD"]
fn a_cancel_reaches_the_backstop_transaction_of_a_read_only_connection() {
    let (worker, stall) = behind_half_open_proxy(true);
    stall.store(true, Ordering::Relaxed);

    send_query(&worker, "SELECT 1 AS one", false);
    let (events, took) = cancel_and_collect(&worker);

    assert!(
        matches!(events.last(), Some(Event::QueryFailed { message, .. }) if message == "cancelled"),
        "the cancel did not end the opening of the backstop transaction: {events:?}"
    );
    assert!(
        took < Duration::from_secs(1),
        "the cancel took {took:?} to reach the backstop transaction"
    );
}

// A tree request waits on the server like a query does; a read that ignored the cancel flag held the
// explorer, and every command behind it, until the connection timed out.
#[test]
#[ignore = "needs MSSQL_TEST_HOST, MSSQL_TEST_PORT and MSSQL_TEST_PASSWORD"]
fn a_tree_request_can_be_cancelled() {
    let (worker, stall) = behind_half_open_proxy(false);
    stall.store(true, Ordering::Relaxed);

    worker
        .commands
        .send(Command::Explore {
            request_id: 1,
            node: Node::Databases,
        })
        .unwrap();
    std::thread::sleep(STARTED);
    let started = Instant::now();
    worker.cancel.store(true, Ordering::Relaxed);
    let event = worker.events.recv_timeout(QUERY_WITHIN).unwrap();

    assert!(
        matches!(&event, Event::ExploreFailed { request_id: 1, message, .. } if message == "cancelled"),
        "the cancel did not end the tree request: {event:?}"
    );
    assert!(
        started.elapsed() < Duration::from_secs(1),
        "the cancel took {:?} to reach the tree request",
        started.elapsed()
    );
}

// A cancel has to end a query on a reader that is already open, not only its first connect, and a
// cancelled read says nothing of the main connection: it is reported as exactly "cancelled", with no
// lost connection and no disconnect behind it.
#[test]
#[ignore = "needs MSSQL_TEST_HOST, MSSQL_TEST_PORT and MSSQL_TEST_PASSWORD"]
fn a_tree_request_on_an_open_reader_can_be_cancelled_without_losing_the_connection() {
    let (worker, stall) = behind_half_open_proxy(false);
    assert!(matches!(
        explore(&worker, 1, &Node::Databases),
        Event::Explored { .. }
    ));
    stall.store(true, Ordering::Relaxed);

    worker
        .commands
        .send(Command::Explore {
            request_id: 2,
            node: Node::Databases,
        })
        .unwrap();
    std::thread::sleep(STARTED);
    let started = Instant::now();
    worker.cancel.store(true, Ordering::Relaxed);
    let event = worker.events.recv_timeout(QUERY_WITHIN).unwrap();

    assert!(
        matches!(&event, Event::ExploreFailed { message, .. } if message == "cancelled"),
        "the cancel did not end a read on an open reader: {event:?}"
    );
    assert!(started.elapsed() < Duration::from_secs(1));
    assert_silent(&worker, "the cancelled read");
}

// A flag left set by a cancel that came too late must not cancel the next request.
#[test]
#[ignore = "needs MSSQL_TEST_HOST, MSSQL_TEST_PORT and MSSQL_TEST_PASSWORD"]
fn a_stale_cancel_flag_does_not_cancel_the_next_tree_request() {
    let worker = connected_worker();
    worker.cancel.store(true, Ordering::Relaxed);

    assert!(matches!(
        explore(&worker, 1, &Node::Databases),
        Event::Explored { .. }
    ));
}

// Every command that waits on the server has to reach the cancel: one that kept a plain wait holds
// the app on a half-open connection.
#[test]
#[ignore = "needs MSSQL_TEST_HOST, MSSQL_TEST_PORT and MSSQL_TEST_PASSWORD"]
fn every_command_that_waits_on_the_server_can_be_cancelled() {
    let database = "master".to_owned();
    let commands = vec![
        Command::Definition {
            request_id: 1,
            database: database.clone(),
            schema: "sys".to_owned(),
            object: "objects".to_owned(),
        },
        Command::TableDetails {
            request_id: 1,
            database: database.clone(),
            schema: "sys".to_owned(),
            table: "objects".to_owned(),
        },
        Command::ScriptSubject {
            request_id: 1,
            database: database.clone(),
            schema: "sys".to_owned(),
            object: "objects".to_owned(),
        },
        Command::SlowFacts {
            request_id: 1,
            database: database.clone(),
            schema: "sys".to_owned(),
            table: "objects".to_owned(),
            rows: None,
        },
        Command::Search {
            request_id: 1,
            database: database.clone(),
            term: "obj".to_owned(),
        },
        Command::ReadSchema {
            request_id: 1,
            database: database.clone(),
        },
        Command::LoadCatalog {
            database: database.clone(),
        },
        Command::UseDatabase("tempdb".to_owned()),
        Command::Health,
    ];
    for (at, command) in commands.into_iter().enumerate() {
        let name = format!("command #{at}");
        let (worker, stall) = behind_half_open_proxy(false);
        stall.store(true, Ordering::Relaxed);
        worker.commands.send(command).unwrap();
        std::thread::sleep(STARTED);
        let started = Instant::now();
        worker.cancel.store(true, Ordering::Relaxed);
        let event = worker.events.recv_timeout(QUERY_WITHIN).unwrap();

        let message = match event {
            Event::DefinitionFailed { message, .. }
            | Event::TableDetailsFailed { message, .. }
            | Event::ScriptSubjectFailed { message, .. }
            | Event::SearchFailed { message, .. }
            | Event::SchemaFailed { message, .. }
            | Event::UseFailed { message, .. }
            | Event::HealthFailed(message) => Some(message),
            // the guard's answer carries no message: a table the user browses is no error, so its
            // arrival within the second is all this can say about the cancel.
            Event::SlowFactsFailed { .. } => None,
            other => panic!("{name} was not cancelled: {other:?}"),
        };
        if let Some(message) = message {
            assert_eq!(message, "cancelled", "{name}");
        }
        assert!(started.elapsed() < Duration::from_secs(1), "{name}");
    }
}

/// Asserts that `events` end the query with exactly "cancelled", with no plan before it, within a
/// second of the cancel.
fn assert_cancelled_at_once(events: &[Event], took: Duration, waiting_on: &str) {
    assert!(
        matches!(events.last(), Some(Event::QueryFailed { message, .. }) if message == "cancelled"),
        "the cancel did not end the wait on {waiting_on}: {events:?}"
    );
    assert!(
        !events
            .iter()
            .any(|event| matches!(event, Event::Plan { .. })),
        "a cancelled query still sent its plan: {events:?}"
    );
    assert!(
        took < Duration::from_secs(1),
        "the cancel took {took:?} to reach {waiting_on}"
    );
}

// The plan request goes out as a batch of its own before the script; a cancel during it that was
// not recorded ran the script anyway, or reported the stall as a lost connection.
#[test]
#[ignore = "needs MSSQL_TEST_HOST, MSSQL_TEST_PORT and MSSQL_TEST_PASSWORD"]
fn a_cancel_reaches_the_plan_request() {
    let (worker, stall) = behind_proxy_stalling_on(false, Some("SET SHOWPLAN_XML ON"));

    send_plan(&worker, "SELECT 1 AS one", false);
    let started = cancel_once_stalled(&worker, &stall);
    let events = collect(&worker, QUERY_WITHIN);

    assert_cancelled_at_once(&events, started.elapsed(), "the plan request");
}

// The plan request is turned off after the script; a cancel there that was not recorded reported the
// query as done, with its plan, on a connection still out of step with the server.
#[test]
#[ignore = "needs MSSQL_TEST_HOST, MSSQL_TEST_PORT and MSSQL_TEST_PASSWORD"]
fn a_cancel_reaches_the_plan_request_being_turned_off() {
    let (worker, stall) = behind_proxy_stalling_on(false, Some("SET STATISTICS XML OFF"));

    send_plan(&worker, "SELECT name FROM sys.objects", true);
    let started = cancel_once_stalled(&worker, &stall);
    let events = collect(&worker, QUERY_WITHIN);

    assert_cancelled_at_once(&events, started.elapsed(), "turning the plan request off");
}

// The backstop transaction is rolled back after the script; a cancel there that was not recorded
// reported the query as done on a connection whose transaction may still be open.
#[test]
#[ignore = "needs MSSQL_TEST_HOST, MSSQL_TEST_PORT and MSSQL_TEST_PASSWORD"]
fn a_cancel_reaches_the_rollback_of_the_backstop_transaction() {
    let (worker, stall) =
        behind_proxy_stalling_on(true, Some("IF @@TRANCOUNT > 0 ROLLBACK TRANSACTION"));

    send_query(&worker, "SELECT 1 AS one", false);
    let started = cancel_once_stalled(&worker, &stall);
    let events = collect(&worker, QUERY_WITHIN);

    assert_cancelled_at_once(&events, started.elapsed(), "the rollback");
}

// A fixed read that failed asks the main connection whether it still answers; a cancel of that probe
// that was taken for a living connection kept a client out of step with the server, and one taken for
// a lost connection told the user the network failed.
#[test]
#[ignore = "needs MSSQL_TEST_HOST, MSSQL_TEST_PORT and MSSQL_TEST_PASSWORD"]
fn a_cancel_reaches_the_probe_after_a_failed_read() {
    let (worker, stall) = behind_proxy_stalling_on(false, Some("SELECT 1"));

    worker
        .commands
        .send(Command::LoadCatalog {
            database: MISSING_DATABASE.to_owned(),
        })
        .unwrap();
    let started = cancel_once_stalled(&worker, &stall);
    let event = worker.events.recv_timeout(QUERY_WITHIN).unwrap();

    assert!(
        matches!(&event, Event::UseFailed { message, .. }
            if message.ends_with("; cancelled") && !message.contains(LOST)),
        "the cancel of the probe was not reported as a cancel: {event:?}"
    );
    assert!(started.elapsed() < Duration::from_secs(1));
}

// Test connection reports the version the server gives, and a wrong password its login error, each
// from one connection that is not kept.
#[test]
#[ignore]
fn test_connection_shows_the_version_or_the_login_error() {
    use osprey::conn::probe::test_connection;
    use osprey::store::profiles::Kind;

    let line = test_connection(Kind::Mssql, &live_server()).expect("the test server answers");
    assert!(
        line.starts_with("Connected: Microsoft SQL Server"),
        "{line}"
    );
    assert!(line.ends_with(" ms"), "{line}");

    let wrong = ConnConfig {
        password: "not-the-password".to_owned(),
        ..live_server()
    };
    let error = test_connection(Kind::Mssql, &wrong).expect_err("a wrong password is refused");
    assert!(error.contains("Login failed"), "{error}");
}

/// A proxy to the live server that counts the connections it carries; returns its port.
fn counting_proxy(counted: Arc<AtomicUsize>) -> u16 {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let server = live_server();
    listener.set_nonblocking(true).unwrap();
    std::thread::spawn(move || {
        loop {
            match listener.accept() {
                Ok((client, _)) => {
                    counted.fetch_add(1, Ordering::Relaxed);
                    client.set_nonblocking(false).unwrap();
                    let upstream = TcpStream::connect((server.host.as_str(), server.port)).unwrap();
                    pipe(client.try_clone().unwrap(), upstream.try_clone().unwrap());
                    pipe(upstream, client);
                }
                Err(error) if error.kind() == ErrorKind::WouldBlock => {
                    std::thread::sleep(Duration::from_millis(10));
                }
                Err(error) => panic!("the proxy stopped accepting: {error}"),
            }
        }
    });
    port
}

// A domain account locks after a few wrong passwords, so a refused Windows login is offered once and
// never again without a click; the container has no domain, so its own login error is the answer.
#[test]
#[ignore]
fn a_windows_login_is_offered_once_and_the_server_refuses_it() {
    use osprey::store::profiles::Auth;

    let counted = Arc::new(AtomicUsize::new(0));
    let port = counting_proxy(Arc::clone(&counted));
    let worker = spawn(|| ());
    worker
        .commands
        .send(Command::Connect(ConnConfig {
            host: "127.0.0.1".to_owned(),
            port,
            user: r"OSPREY\nobody".to_owned(),
            password: "not-a-domain-password".to_owned(),
            auth: Auth::Windows,
            ..live_server()
        }))
        .unwrap();

    let event = worker.events.recv_timeout(QUERY_WITHIN).unwrap();
    let Event::ConnectFailed { message } = &event else {
        panic!("a domain login has no account on this server: {event:?}");
    };
    assert!(message.contains("Login failed"), "{message}");
    assert!(
        !message.contains("not-a-domain-password"),
        "the password reached the error: {message}"
    );
    assert!(
        matches!(
            worker.events.recv_timeout(SILENCE),
            Err(RecvTimeoutError::Timeout)
        ),
        "the worker answered twice for one login"
    );
    assert_eq!(counted.load(Ordering::Relaxed), 1, "one login attempt");
}
