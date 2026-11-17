//! Live tests against a Redis server named entirely by the environment: run with
//! `REDIS_TEST_HOST=<host> REDIS_TEST_PORT=<port> REDIS_TEST_PASSWORD=<pw>` in front of
//! `cargo test --test live_redis -- --ignored`. These tests write and delete keys, so the port has
//! to name a scratch server, never the default one.

use std::fmt::Write as _;
use std::io::{ErrorKind, Read, Write};
use std::net::{Shutdown, TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc::RecvTimeoutError;
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::Duration;

use osprey::conn::config::DbKey;
use osprey::db::catalog::Item;
use osprey::db::protocol::Event;
use osprey::engine::health::Level;
use osprey::kv::protocol::{
    KeyCursor, KeyHeader, KvCommand, KvConfig, StreamConsumer, StreamGroup, Ttl,
};
use osprey::kv::reply::FOLDER_KEYS;
use osprey::kv::worker::{KvHandle, spawn};

/// How long the server may take for one command.
const QUERY_WITHIN: Duration = Duration::from_secs(10);
/// How long the worker may stay silent after a query ended, which is how long its context event is
/// given to arrive.
const SILENCE: Duration = Duration::from_millis(300);
/// How a command that lost its connection ends its message; it reopens on the next command, never
/// inside this one.
const LOST: &str = "the connection was lost, reconnecting on the next run";
/// What a health poll says while the connection waits to be reopened by the next run.
const HEALTH_LOST: &str = "the connection was lost";
/// The port Redis listens on by default: these tests write, so they never run against it.
const DEFAULT_PORT: u16 = 6379;
/// Keys one `MSET` or `UNLINK` line moves.
const SEED_BATCH: usize = 1_000;
/// Keys under one prefix for the scan that has to stop at the worker's limit of 10 000: enough that
/// the limit is passed well before the cursor runs out.
const SEED_LIMIT: usize = 12_000;
/// Lines of `PING` the cancel test runs: enough that the flag lands long before the last one.
const CANCEL_LINES: usize = 1_000;
/// Keys under one prefix for the cancelled scan: enough rounds of `SCAN` that the flag lands between
/// two of them.
const SEED_CANCEL: usize = 5_000;
/// Fields, members, elements or entries one live test puts in one key: enough that the worker's
/// page of 1 000 is not the whole of it.
const KEY_ENTRIES: usize = 2_500;
/// Entries one page of a key holds: what the worker reads at a time.
const PAGE: usize = 1_000;
/// Bytes of a string value one read takes: what the worker cuts a longer value at.
const MEBYTE: usize = 1 << 20;
/// Query ids: every query of this suite gets its own, so an event can be traced back to its query.
static QUERY_ID: AtomicU64 = AtomicU64::new(1);

/// The server these tests run against, named entirely by the environment: without one there is
/// nothing to test, and a suite that skipped everything would read as one that passed.
fn live_server() -> KvConfig {
    let port = std::env::var("REDIS_TEST_PORT")
        .expect("REDIS_TEST_PORT names the scratch Redis server these tests run against")
        .parse::<u16>()
        .expect("REDIS_TEST_PORT is not a port");
    assert_ne!(
        port, DEFAULT_PORT,
        "REDIS_TEST_PORT names the default Redis port, which is not a scratch server"
    );
    KvConfig {
        host: std::env::var("REDIS_TEST_HOST").unwrap_or_else(|_| "127.0.0.1".to_owned()),
        port,
        password: std::env::var("REDIS_TEST_PASSWORD")
            .expect("REDIS_TEST_PASSWORD names the password of the scratch server"),
        ..KvConfig::default()
    }
}

/// A Redis thread with a live connection, set up as asked. A connect that fails is a failing test:
/// these tests only run against a server that was named.
fn connected(setup: impl FnOnce(&mut KvConfig)) -> KvHandle {
    let mut cfg = live_server();
    setup(&mut cfg);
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
    worker
}

/// Runs `script` as one query and returns its events, which end in `QueryDone` or `QueryFailed`.
fn run(worker: &KvHandle, script: &str, allow_write: bool) -> Vec<Event> {
    worker
        .commands
        .send(KvCommand::Execute {
            query_id: QUERY_ID.fetch_add(1, Ordering::Relaxed),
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
fn run_moved(worker: &KvHandle, script: &str, allow_write: bool) -> Vec<Event> {
    let mut events = run(worker, script, allow_write);
    while let Ok(event) = worker.events.recv_timeout(SILENCE) {
        events.push(event);
    }
    events
}

/// The events of a query as one line each: the set it opens with its columns, the rows it ships with
/// their cells, and the end with its total. One comparison pins the order of the events, the numbers
/// of the sets, the columns of each set and the rows the query counted.
fn outline(events: &[Event]) -> Vec<String> {
    events.iter().map(line_of).collect()
}

/// One event as the line [`outline`] draws it.
fn line_of(event: &Event) -> String {
    match event {
        Event::ResultStarted {
            set_index, columns, ..
        } => format!(
            "set {set_index} {}",
            columns
                .iter()
                .map(|c| format!("{}:{}", c.name, c.type_name))
                .collect::<Vec<_>>()
                .join(",")
        ),
        Event::Rows {
            set_index, rows, ..
        } => format!(
            "rows {set_index} {}",
            (0..rows.row_count())
                .map(|row| (0..rows.columns().len())
                    .map(|col| rows.cell(row, col).unwrap_or("<nil>"))
                    .collect::<Vec<_>>()
                    .join(","))
                .collect::<Vec<_>>()
                .join(" | ")
        ),
        Event::QueryDone { total_rows, .. } => format!("done {total_rows}"),
        Event::QueryFailed { message, .. } => format!("failed {message}"),
        Event::ContextChanged(DbKey { database, .. }) => format!("context {database}"),
        other => format!("{other:?}"),
    }
}

/// The message of the failure a query ended with; a query that ended any other way fails the test.
fn failure(events: &[Event]) -> String {
    match events.last() {
        Some(Event::QueryFailed { message, .. }) => message.clone(),
        other => panic!("the query did not fail, it ended in {other:?}"),
    }
}

/// Puts `count` string keys under `prefix`, in lines of [`SEED_BATCH`] pairs.
fn seed(worker: &KvHandle, prefix: &str, count: usize) {
    for start in (0..count).step_by(SEED_BATCH) {
        let mut line = String::from("MSET");
        for n in start..(start + SEED_BATCH).min(count) {
            let _ = write!(line, " {prefix}key{n} v");
        }
        assert!(
            matches!(
                run(worker, &line, true).last(),
                Some(Event::QueryDone { .. })
            ),
            "{count} keys did not go in"
        );
    }
}

/// Deletes what [`seed`] put under `prefix`.
fn unseed(worker: &KvHandle, prefix: &str, count: usize) {
    for start in (0..count).step_by(SEED_BATCH) {
        let mut line = String::from("UNLINK");
        for n in start..(start + SEED_BATCH).min(count) {
            let _ = write!(line, " {prefix}key{n}");
        }
        run(worker, &line, true);
    }
}

/// Deletes the keys a test made by name, so the next run starts on an empty prefix.
fn clear(worker: &KvHandle, keys: &[&str]) {
    let script = format!("DEL {}", keys.join(" "));
    assert!(
        matches!(
            run(worker, &script, true).last(),
            Some(Event::QueryDone { .. })
        ),
        "{script} did not delete"
    );
}

/// A proxy on a fixed local port to the scratch server that can be killed — every connection it
/// carries closed and its port no longer listening, as a dropped VPN leaves it — and started again
/// on the same port, as the network that comes back.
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
    /// A proxy to the scratch server on a free local port.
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

/// Accepts connections on `listener` until stopped, piping each to the scratch server.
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

/// A Redis thread connected through `proxy`.
fn through(proxy: &KillableProxy) -> KvHandle {
    let port = proxy.port;
    connected(|cfg| {
        cfg.host = "127.0.0.1".to_owned();
        cfg.port = port;
    })
}

/// Reads the folder table of `keys` as one query and returns its events, which end in `QueryDone`
/// or `QueryFailed`.
fn read_folder(worker: &KvHandle, keys: &[String]) -> Vec<Event> {
    worker
        .commands
        .send(KvCommand::FolderTable {
            query_id: QUERY_ID.fetch_add(1, Ordering::Relaxed),
            keys: keys.to_vec(),
        })
        .unwrap();

    let mut events = Vec::new();
    loop {
        let event = match worker.events.recv_timeout(QUERY_WITHIN) {
            Ok(event) => event,
            Err(RecvTimeoutError::Timeout) => panic!("the folder table never answered"),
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

/// Puts `count` hashes of two fields under `prefix`, in lines of [`SEED_BATCH`] keys.
fn seed_hashes(worker: &KvHandle, prefix: &str, count: usize) {
    for start in (0..count).step_by(SEED_BATCH) {
        let script: String = (start..(start + SEED_BATCH).min(count))
            .map(|n| format!("HSET {prefix}{n} name \"Klant {n}\" city Antwerpen\n"))
            .collect();
        assert!(
            matches!(
                run(worker, &script, true).last(),
                Some(Event::QueryDone { .. })
            ),
            "{count} hashes did not go in"
        );
    }
}

/// Deletes `count` hashes under `prefix`.
fn unseed_hashes(worker: &KvHandle, prefix: &str, count: usize) {
    for start in (0..count).step_by(SEED_BATCH) {
        let script: String = (start..(start + SEED_BATCH).min(count))
            .map(|n| format!("UNLINK {prefix}{n}\n"))
            .collect();
        run(worker, &script, true);
    }
}

/// A proxy on a free local port that copies every command to the scratch server and writes down the
/// ones it carried, so a test can say which commands the app sent and which it never sent.
struct RecordingProxy {
    port: u16,
    commands: Arc<Mutex<Vec<String>>>,
    stop: Arc<AtomicBool>,
    acceptor: Option<JoinHandle<()>>,
}

impl RecordingProxy {
    /// A proxy to the scratch server on a free local port.
    fn start() -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let server = live_server();
        let commands = Arc::new(Mutex::new(Vec::new()));
        let stop = Arc::new(AtomicBool::new(false));
        listener.set_nonblocking(true).unwrap();
        let acceptor = {
            let commands = Arc::clone(&commands);
            let stop = Arc::clone(&stop);
            std::thread::spawn(move || {
                while !stop.load(Ordering::Relaxed) {
                    match listener.accept() {
                        Ok((client, _)) => {
                            client.set_nonblocking(false).unwrap();
                            let upstream =
                                TcpStream::connect((server.host.as_str(), server.port)).unwrap();
                            record(
                                client.try_clone().unwrap(),
                                upstream.try_clone().unwrap(),
                                Arc::clone(&commands),
                            );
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
        RecordingProxy {
            port,
            commands,
            stop,
            acceptor: Some(acceptor),
        }
    }

    /// The commands sent so far, each as its command and its subcommand.
    fn commands(&self) -> Vec<String> {
        self.commands.lock().unwrap().clone()
    }
}

impl Drop for RecordingProxy {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(acceptor) = self.acceptor.take() {
            let _ = acceptor.join();
        }
    }
}

/// Copies `from` into `to` on a thread of its own, recording every RESP command array it carries.
fn record(mut from: TcpStream, mut to: TcpStream, out: Arc<Mutex<Vec<String>>>) {
    std::thread::spawn(move || {
        let mut held = Vec::new();
        let mut chunk = [0u8; 8192];
        loop {
            let read = match from.read(&mut chunk) {
                Ok(0) | Err(_) => break,
                Ok(read) => read,
            };
            if to
                .write_all(&chunk[..read])
                .and_then(|_| to.flush())
                .is_err()
            {
                break;
            }
            held.extend_from_slice(&chunk[..read]);
            let mut sent = out.lock().unwrap();
            sent.extend(resp_commands(&held));
            drop(sent);
            held.drain(..complete_commands(&held));
        }
        let _ = to.shutdown(Shutdown::Both);
    });
}

/// The commands the front of `bytes` carries, each as its command and its subcommand.
fn resp_commands(bytes: &[u8]) -> Vec<String> {
    let mut out = Vec::new();
    let mut at = 0;
    while let Some((command, next)) = one_command(bytes, at) {
        out.push(command);
        at = next;
    }
    out
}

/// How many bytes of `bytes` are complete commands.
fn complete_commands(bytes: &[u8]) -> usize {
    let mut at = 0;
    while let Some((_, next)) = one_command(bytes, at) {
        at = next;
    }
    at
}

/// The command at `at` of `bytes`: a RESP array of bulk strings, as both protocols send one, read
/// as its first two arguments; None when the array is not there yet.
fn one_command(bytes: &[u8], mut at: usize) -> Option<(String, usize)> {
    if bytes.get(at) != Some(&b'*') {
        return None;
    }
    at += 1;
    let (count, next) = resp_number(bytes, at)?;
    at = next;
    let mut words = Vec::new();
    for _ in 0..count {
        if bytes.get(at) != Some(&b'$') {
            return None;
        }
        at += 1;
        let (len, next) = resp_number(bytes, at)?;
        at = next;
        let end = at.checked_add(len)?;
        if bytes.len() < end + 2 || bytes[end] != b'\r' || bytes[end + 1] != b'\n' {
            return None;
        }
        if words.len() < 2 {
            words.push(String::from_utf8_lossy(&bytes[at..end]).to_uppercase());
        }
        at = end + 2;
    }
    Some((words.join(" "), at))
}

/// The number on one RESP line, and where the line after it starts.
fn resp_number(bytes: &[u8], at: usize) -> Option<(usize, usize)> {
    let line = bytes[at..].iter().position(|byte| *byte == b'\n')? + at;
    let number = std::str::from_utf8(&bytes[at..line])
        .ok()?
        .trim()
        .parse()
        .ok()?;
    Some((number, line + 1))
}

/// Checks nothing arrives within [`SILENCE`]: a lost connection waits for the next command.
fn assert_silent(worker: &KvHandle, after: &str) {
    let next = worker.events.recv_timeout(SILENCE);
    assert!(
        matches!(next, Err(RecvTimeoutError::Timeout)),
        "something arrives after {after}: {next:?}"
    );
}

/// The answer of one scan of `prefix`.
fn scan(worker: &KvHandle, prefix: &str) -> (Vec<Item>, bool) {
    let request_id = QUERY_ID.fetch_add(1, Ordering::Relaxed);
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
// line, or a database named something other than `redis://host:port` and the index the URL opened,
// files every query somewhere else.
#[test]
#[ignore]
fn connect_names_the_server_and_the_database_it_opened() {
    let cfg = live_server();
    let cfg = KvConfig { db: 2, ..cfg };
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

    let info = info_server(&cfg);
    let version = info
        .split("redis_version:")
        .nth(1)
        .and_then(|rest| rest.lines().next())
        .expect("the scratch server reports no redis_version")
        .trim();
    assert_eq!(
        server.as_deref(),
        Some(format!("Redis {version}").as_str()),
        "the version line of an INFO reply carries other redis_ lines around it: {info}"
    );
    assert_eq!(
        context,
        Some(DbKey {
            server_name: format!("redis://{}:{}", cfg.host, cfg.port),
            database: "2".to_owned(),
        })
    );
}

/// The `INFO server` reply of the scratch server, read without the worker.
fn info_server(cfg: &KvConfig) -> String {
    let client = redis::Client::open(cfg.url()).unwrap();
    let mut con = client.get_connection().unwrap();
    redis::cmd("INFO").arg("server").query(&mut con).unwrap()
}

// A server that answers the first command with an error is not a connection: reporting it connected
// leaves the bar saying one thing and every command answering NOAUTH.
#[test]
#[ignore]
fn a_wrong_password_ends_the_connect() {
    let cfg = live_server();
    let worker = spawn(|| {});
    worker
        .commands
        .send(KvCommand::Connect(KvConfig {
            password: "not the password".to_owned(),
            ..cfg
        }))
        .unwrap();

    let event = worker.events.recv_timeout(QUERY_WITHIN).unwrap();
    let Event::ConnectFailed { message } = event else {
        panic!("the server took a wrong password and the UI was told {event:?}");
    };
    let words = message.to_uppercase();
    assert!(
        words.contains("PASS") || words.contains("AUTH"),
        "the server's own words never reached the UI: {message}"
    );
}

// A login no password was sent for is refused by the first command rather than by AUTH, so it is a
// different error than the wrong password above and has to be recognised as one: a connection that
// answers every command with NOAUTH is not a connection.
#[test]
#[ignore]
fn a_missing_password_ends_the_connect() {
    let cfg = live_server();
    let worker = spawn(|| {});
    worker
        .commands
        .send(KvCommand::Connect(KvConfig {
            password: String::new(),
            ..cfg
        }))
        .unwrap();

    let event = worker.events.recv_timeout(QUERY_WITHIN).unwrap();
    let Event::ConnectFailed { message } = event else {
        panic!("the server asked for a password and the UI was told {event:?}");
    };
    assert!(
        message.to_uppercase().contains("NOAUTH"),
        "the server's refusal is not in its own words: {message}"
    );
}

// `INFO` sits in the ACL categories `@slow` and `@dangerous`, so the natural account for a read-only
// profile — `+@read` — is refused it. That may not cost the connection: every read command works,
// only the version the status bar shows is missing.
#[test]
#[ignore]
fn an_account_that_may_not_run_info_still_connects() {
    let admin = connected(|_| {});
    let reader = "osprey-test-reader";
    let key = "osprey-test:info-not-allowed:key";

    run(
        &admin,
        &format!("SET {key} readable\nACL SETUSER {reader} on >secret ~* -@all +@read"),
        true,
    );

    let worker = spawn(|| {});
    worker
        .commands
        .send(KvCommand::Connect(KvConfig {
            user: reader.to_owned(),
            password: "secret".to_owned(),
            ..live_server()
        }))
        .unwrap();
    let mut server = None;
    while let Ok(event) = worker.events.recv_timeout(QUERY_WITHIN) {
        match event {
            Event::Connected { server: name } => server = Some(name),
            Event::ContextChanged(_) if server.is_some() => break,
            Event::ConnectFailed { message } => panic!("the reader was refused: {message}"),
            _ => {}
        }
    }
    assert_eq!(
        server.as_deref(),
        Some("Redis"),
        "INFO is not part of +@read, so there is no version to show"
    );
    assert_eq!(
        outline(&run(&worker, &format!("GET {key}"), false)),
        ["set 0 value:", "rows 0 readable", "done 1"],
        "the account that may read everything cannot read"
    );

    run(&admin, &format!("ACL DELUSER {reader}"), true);
    clear(&admin, &[key]);
}

// A GET and an HGETALL in one script are two sets, announced before their rows and numbered in order;
// a blank line is no command, so it opens no set and costs the numbering nothing.
#[test]
#[ignore]
fn get_and_hgetall_come_back_as_their_own_tables() {
    let worker = connected(|_| {});
    let key = "osprey-test:get-and-hgetall:name";
    let hash = "osprey-test:get-and-hgetall:row";

    run(
        &worker,
        &format!("SET {key} ada\nHSET {hash} name ada\nHSET {hash} city gent"),
        true,
    );
    assert_eq!(
        outline(&run(
            &worker,
            &format!("GET {key}\n\n   \nHGETALL {hash}"),
            false
        )),
        [
            "set 0 value:",
            "rows 0 ada",
            "set 1 field:,value:",
            "rows 1 name,ada | city,gent",
            "done 3",
        ]
    );

    clear(&worker, &[key, hash]);
}

// A password the server holds never reaches the grid, also on a read-only profile.
#[test]
#[ignore]
fn config_get_requirepass_is_masked() {
    let guarded = connected(|cfg| cfg.read_only = true);
    let shown = outline(&run(&guarded, "CONFIG GET requirepass", false));
    assert_eq!(shown[1], "rows 0 requirepass,***", "{shown:?}");
}

// The bundled diagnostics run on a read-only profile as they are: header comments included, the
// slow-log threshold behind the entries as a second set, one row per client and per command.
#[test]
#[ignore]
fn the_bundled_diagnostics_run_on_a_read_only_profile() {
    let admin = connected(|_| {});
    let before = outline(&run(&admin, "CONFIG GET slowlog-log-slower-than", false))[1].clone();
    let before = before.rsplit(',').next().unwrap_or("10000").to_owned();
    run(&admin, "CONFIG SET slowlog-log-slower-than 0", true);
    run(&admin, "PING", false);
    let guarded = connected(|cfg| cfg.read_only = true);

    let diagnostics = |name: &str| {
        osprey::diag::load(osprey::engine::Kind::Redis, None)
            .into_iter()
            .find(|d| d.title == name)
            .unwrap_or_else(|| panic!("no diagnostic {name}"))
            .text
    };

    let slow = outline(&run(&guarded, &diagnostics("Slow log"), false));
    assert_eq!(
        slow[0], "set 0 id:int,time:,duration_us:int,command:,client:",
        "{slow:?}"
    );
    assert!(slow[1].contains(",PING,"), "{slow:?}");
    assert_eq!(slow[2], "set 1 field:,value:", "{slow:?}");
    assert_eq!(slow[3], "rows 1 slowlog-log-slower-than,0", "{slow:?}");

    let clients = outline(&run(&guarded, &diagnostics("Clients"), false));
    assert!(clients[0].starts_with("set 0 id:,addr:"), "{clients:?}");
    assert!(clients[0].contains(",cmd:"), "{clients:?}");
    assert!(clients[1].contains("client|list"), "{clients:?}");

    let stats = outline(&run(&guarded, &diagnostics("Command stats"), false));
    assert_eq!(
        stats[0], "set 0 command:,calls:int,usec:int,usec_per_call:float",
        "{stats:?}"
    );
    assert!(
        stats[1].starts_with("rows 0 ping,") || stats[1].contains(" | ping,"),
        "{stats:?}"
    );

    let config = outline(&run(&guarded, &diagnostics("Configuration"), false));
    assert_eq!(config[0], "set 0 field:,value:", "{config:?}");
    run(
        &admin,
        &format!("CONFIG SET slowlog-log-slower-than {before}"),
        true,
    );
}

// A line the parser refuses ends the script: the user reading the grid cannot tell which of the
// lines behind it ran, so none of them may.
#[test]
#[ignore]
fn a_parse_error_ends_the_query_and_skips_the_rest_of_the_script() {
    let worker = connected(|_| {});
    let key = "osprey-test:parse-error:key";

    let lines = outline(&run(
        &worker,
        &format!("SET {key} one\nGET \"oops\nSET {key} two"),
        true,
    ));
    assert_eq!(&lines[..2], ["set 0 value:", "rows 0 OK"], "line 1 ran");
    assert!(lines[2].starts_with("failed"), "{}", lines[2]);
    assert_eq!(
        lines.len(),
        3,
        "a line behind the parse error ran: {lines:?}"
    );

    assert_eq!(
        outline(&run(&worker, &format!("GET {key}"), false)),
        ["set 0 value:", "rows 0 one", "done 1"],
        "the line behind the parse error wrote anyway"
    );
    clear(&worker, &[key]);
}

// The gate is the only line Redis has: a refused command has to end the script, say so, and leave
// the key it was aimed at as it was.
#[test]
#[ignore]
fn a_read_only_refusal_skips_the_rest_of_the_script() {
    let worker = connected(|_| {});
    let key = "osprey-test:read-only-refuses:key";
    run(&worker, &format!("SET {key} before"), true);

    let guarded = connected(|cfg| cfg.read_only = true);
    let lines = outline(&run(
        &guarded,
        &format!("GET {key}\nSET {key} after\nGET {key}"),
        false,
    ));
    assert_eq!(
        &lines[..2],
        ["set 0 value:", "rows 0 before"],
        "the line before the refusal ran"
    );
    assert!(lines[2].starts_with("failed read-only"), "{}", lines[2]);
    assert_eq!(lines.len(), 3, "a line behind the refusal ran: {lines:?}");

    assert_eq!(
        outline(&run(&guarded, &format!("GET {key}"), false)),
        ["set 0 value:", "rows 0 before", "done 1"],
        "the refused SET changed the key"
    );
    clear(&worker, &[key]);
}

// A command the gate lets through, answered by the server with an error, ends the script too, and
// carries the server's own words to the UI rather than the driver's name for the kind of error.
#[test]
#[ignore]
fn a_server_error_skips_the_rest_of_the_script() {
    let worker = connected(|_| {});
    let key = "osprey-test:server-error:key";

    let lines = outline(&run(
        &worker,
        &format!("SET {key} one\nGET\nSET {key} two"),
        true,
    ));
    assert_eq!(&lines[..2], ["set 0 value:", "rows 0 OK"], "line 1 ran");
    assert!(
        lines[2].starts_with("failed ERR wrong number of arguments"),
        "{}",
        lines[2]
    );
    assert_eq!(lines.len(), 3, "a line behind the error ran: {lines:?}");

    assert_eq!(
        outline(&run(&worker, &format!("GET {key}"), false)),
        ["set 0 value:", "rows 0 one", "done 1"],
        "the line behind the error wrote anyway"
    );
    clear(&worker, &[key]);
}

// The override is for one Execute only: it lets that SET through, and the very next run of the same
// line is refused again.
#[test]
#[ignore]
fn the_write_override_lets_one_set_through() {
    let worker = connected(|cfg| cfg.read_only = true);
    let key = "osprey-test:write-override:key";

    assert_eq!(
        outline(&run(&worker, &format!("SET {key} written"), true)),
        ["set 0 value:", "rows 0 OK", "done 1"]
    );
    let message = failure(&run(&worker, &format!("SET {key} again"), false));
    assert!(message.contains("read-only"), "{message}");
    assert_eq!(
        outline(&run(&worker, &format!("GET {key}"), false)),
        ["set 0 value:", "rows 0 written", "done 1"]
    );

    clear(&worker, &[key]);
}

// A SELECT moves the session: the database the tab shows, and the database its next command runs in,
// have to follow it, and the database left behind keeps its own keys.
#[test]
#[ignore]
fn select_moves_the_session_and_the_context_the_ui_shows() {
    let worker = connected(|_| {});
    let key = "osprey-test:select:key";

    let lines = outline(&run_moved(
        &worker,
        &format!("SET {key} zero\nSELECT 3\nSET {key} three"),
        true,
    ));
    assert!(
        lines.contains(&"context 3".to_owned()),
        "the UI is never told where the session went: {lines:?}"
    );

    assert_eq!(
        outline(&run(
            &worker,
            &format!("GET {key}\nSELECT 0\nGET {key}"),
            false
        )),
        [
            "set 0 value:",
            "rows 0 three",
            "set 1 value:",
            "rows 1 OK",
            "set 2 value:",
            "rows 2 zero",
            "done 3",
        ],
        "db 3 and db 0 do not hold their own value"
    );

    clear(&worker, &[key]);
    run(&worker, &format!("SELECT 3\nDEL {key}"), true);
}

// A query that failed part way can still have moved the session: the database the tab shows, and the
// one its next query and the key tree run against, have to follow the connection.
#[test]
#[ignore]
fn a_failing_line_after_a_select_still_reports_the_database() {
    let worker = connected(|_| {});
    let lines = outline(&run_moved(&worker, "SELECT 1\nNOSUCHCMD", false));

    assert!(
        lines.iter().any(|line| line.starts_with("failed")),
        "the query did not fail: {lines:?}"
    );
    assert!(
        !lines.iter().any(|line| line.starts_with("done")),
        "the query ended as if every line had run: {lines:?}"
    );
    assert_eq!(
        lines.last().map(String::as_str),
        Some("context 1"),
        "the session sits in db 1 while the UI still shows 0: {lines:?}"
    );
}

// The flag is read between lines: a script the user stops has to end where it stands, not run its
// remaining lines into the grid after the tab was told it was cancelled.
#[test]
#[ignore]
fn a_cancelled_script_stops_at_the_line_it_reached() {
    let worker = connected(|_| {});
    worker
        .commands
        .send(KvCommand::Execute {
            query_id: QUERY_ID.fetch_add(1, Ordering::Relaxed),
            script: "PING\n".repeat(CANCEL_LINES),
            allow_write: false,
        })
        .unwrap();

    let mut sets = 0;
    let mut end = None;
    while let Ok(event) = worker.events.recv_timeout(QUERY_WITHIN) {
        match event {
            Event::Rows { .. } => {
                sets += 1;
                if sets == 1 {
                    worker.cancel.store(true, Ordering::Relaxed);
                }
            }
            Event::QueryDone { total_rows, .. } => {
                end = Some(format!("done {total_rows}"));
                break;
            }
            Event::QueryFailed { message, .. } => {
                end = Some(format!("failed {message}"));
                break;
            }
            _ => {}
        }
    }

    assert_eq!(
        end.as_deref(),
        Some("failed cancelled"),
        "{sets} of {CANCEL_LINES} lines ran"
    );
    assert!(sets < CANCEL_LINES, "the script ran to its last line");
}

// The scan reads the flag between its rounds: a folder the user stopped has to say so, rather than
// hand the tree a part of the keyspace that looks like the whole of it.
#[test]
#[ignore]
fn a_cancelled_scan_reports_scan_failed() {
    let worker = connected(|_| {});
    let prefix = "osprey-test:cancelled-scan:";
    seed(&worker, prefix, SEED_CANCEL);

    // The worker clears the flag when the scan starts, so a single raise can land before that clear
    // and be swallowed: keep raising, from before the command goes out until the answer comes.
    let answered = Arc::new(AtomicBool::new(false));
    let raising = {
        let cancel = Arc::clone(&worker.cancel);
        let answered = Arc::clone(&answered);
        std::thread::spawn(move || {
            while !answered.load(Ordering::Relaxed) {
                cancel.store(true, Ordering::Relaxed);
                std::hint::spin_loop();
            }
        })
    };
    worker
        .commands
        .send(KvCommand::Scan {
            request_id: 3,
            prefix: prefix.to_owned(),
        })
        .unwrap();
    let event = worker.events.recv_timeout(QUERY_WITHIN).unwrap();
    answered.store(true, Ordering::Relaxed);
    raising.join().unwrap();

    match event {
        Event::ScanFailed {
            request_id: 3,
            prefix: p,
            message,
        } => {
            assert_eq!(p, prefix, "the answer belongs to the folder that asked");
            assert_eq!(message, "cancelled");
        }
        other => panic!("the scan ran on: {other:?}"),
    }
    unseed(&worker, prefix, SEED_CANCEL);
}

// A folder lists exactly its own keys, sorted, each with the type the tree opens it with. The
// sibling differs from the prefix by one character, so a scan that dropped its MATCH shows it.
#[test]
#[ignore]
fn scan_lists_a_prefix_with_the_type_of_every_key() {
    let worker = connected(|_| {});
    let prefix = "osprey-test:scan-of-a-prefix:";
    let hash = format!("{prefix}b-hash");
    let string = format!("{prefix}a-string");
    let list = format!("{prefix}c-list");
    let sibling = "osprey-test:scan-of-a-prefix-x:outside";

    run(
        &worker,
        &format!("SET {string} one\nHSET {hash} f v\nLPUSH {list} x\nSET {sibling} no"),
        true,
    );
    let (keys, complete) = scan(&worker, prefix);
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

    clear(
        &worker,
        &[string.as_str(), hash.as_str(), list.as_str(), sibling],
    );
}

// A folder whose name holds a glob character is matched as written: an unescaped `*` turns into a
// pattern that lists the keys of the folder next to it.
#[test]
#[ignore]
fn a_prefix_holding_a_glob_character_is_matched_literally() {
    let worker = connected(|_| {});
    let prefix = r"osprey-test:glob-escape:a*:";
    let inside = format!("{prefix}x");
    let neighbour = "osprey-test:glob-escape:ab:x";

    run(
        &worker,
        &format!("SET {inside} in\nSET {neighbour} out"),
        true,
    );
    let (keys, complete) = scan(&worker, prefix);
    assert!(complete, "the cursor came back to 0");
    assert_eq!(
        keys,
        [Item {
            name: inside.clone(),
            detail: "string".to_owned(),
        }],
        "a folder named `a*:` is not the folder `ab:`"
    );

    clear(&worker, &[inside.as_str(), neighbour]);
}

// A key that is not UTF-8 must not fail the scan of its folder, shows escaped, and is typed back
// with the same escapes: reading the scan as text refuses the whole folder, and a lossy name would
// open another key.
#[test]
#[ignore]
fn a_binary_key_is_listed_escaped_and_read_by_its_escape() {
    let worker = connected(|_| {});
    let prefix = "osprey-test:binary:";
    let escaped = format!("{prefix}\\xff\\xfe");

    run(&worker, &format!("SET \"{escaped}\" raw"), true);
    let (keys, complete) = scan(&worker, prefix);
    assert!(complete, "the cursor came back to 0");
    assert_eq!(
        keys,
        [Item {
            name: escaped.clone(),
            detail: "string".to_owned(),
        }]
    );
    assert_eq!(
        outline(&run(&worker, &format!("GET \"{escaped}\""), false)),
        ["set 0 value:", "rows 0 raw", "done 1"]
    );

    run(&worker, &format!("DEL \"{escaped}\""), true);
}

// A comment line before a command must not make the script a write: the gate reading `#` as a
// command refuses a read-only profile's PING.
#[test]
#[ignore]
fn a_comment_line_before_ping_runs_ping_on_a_read_only_profile() {
    let worker = connected(|cfg| cfg.read_only = true);

    assert_eq!(
        outline(&run(&worker, "# check the link\nPING", false)),
        ["set 0 value:", "rows 0 PONG", "done 1"]
    );
}

// A scan stops at 10 000 keys and says the folder is not complete: a tree showing a partial folder
// as the whole of it hides keys the user will never find.
#[test]
#[ignore]
fn a_scan_that_reaches_the_limit_reports_an_incomplete_folder() {
    let worker = connected(|_| {});
    let prefix = "osprey-test:scan-at-the-limit:";
    seed(&worker, prefix, SEED_LIMIT);

    let (keys, complete) = scan(&worker, prefix);
    assert!(
        !complete,
        "the folder was reported complete at {} keys",
        keys.len()
    );
    assert!(
        keys.len() >= 10_000,
        "the scan stopped after {} keys, below the limit",
        keys.len()
    );

    unseed(&worker, prefix, SEED_LIMIT);
}

// Health is read from the real `INFO`: every figure the pill and its list promise has to come out
// of a server's reply, and the read must not depend on the read-only gate.
#[test]
#[ignore]
fn health_reports_memory_clients_uptime_persistence_and_keys() {
    let worker = connected(|cfg| cfg.read_only = true);
    worker.commands.send(KvCommand::Health).unwrap();

    let health = match worker.events.recv_timeout(QUERY_WITHIN).unwrap() {
        Event::Health(health) => health,
        Event::HealthFailed(message) => panic!("health failed: {message}"),
        _ => panic!("health was answered with another event"),
    };
    for label in ["Memory", "Clients", "Uptime", "Persistence", "Keys"] {
        let item = health.items.iter().find(|item| item.label == label);
        assert!(
            item.is_some_and(|item| item.level != Level::Unknown),
            "no readable {label} item in {:?}",
            health.items
        );
    }
}

// A dropped network left a socket answering "Broken pipe" to every command while the UI showed it
// connected, and a reopened connection landed in the profile's database, not the one SELECT chose.
#[test]
#[ignore]
fn a_dropped_connection_reopens_on_the_next_run_in_the_database_it_was_in() {
    let mut proxy = KillableProxy::start();
    let worker = through(&proxy);
    run_moved(&worker, "SELECT 3", false);

    proxy.kill();
    let lost = failure(&run(&worker, "PING", false));
    assert!(
        lost.ends_with(LOST),
        "the run on the dropped connection does not say it reconnects: {lost}"
    );
    assert_silent(&worker, "the lost run");

    proxy.revive();
    let events = run(&worker, "PING", false);
    assert!(
        matches!(events.first(), Some(Event::Connected { .. })),
        "the UI is not told the connection reopened, so its key tree stays stale: {events:?}"
    );
    let lines = outline(&events[1..]);
    assert_eq!(
        lines.first().map(String::as_str),
        Some("context 3"),
        "the reopened connection is not back in database 3: {lines:?}"
    );
    assert_eq!(
        lines.last().map(String::as_str),
        Some("done 1"),
        "the run after the network came back failed: {lines:?}"
    );
}

// A reopen that fails has to close the link with its reason: a slot left lost would retry on every
// command, and one closed without a word leaves the user guessing why.
#[test]
#[ignore]
fn a_reopen_that_fails_says_why_and_disconnects() {
    let mut proxy = KillableProxy::start();
    let worker = through(&proxy);

    proxy.kill();
    failure(&run(&worker, "PING", false));
    let reason = failure(&run(&worker, "PING", false));
    assert!(
        reason.starts_with("reconnecting failed: ") && reason.len() > "reconnecting failed: ".len(),
        "the failed reopen does not say why: {reason}"
    );
    assert!(
        matches!(
            worker.events.recv_timeout(QUERY_WITHIN),
            Ok(Event::Disconnected)
        ),
        "the UI is not told its connection is gone"
    );
    assert_silent(&worker, "Disconnected");
    assert_eq!(failure(&run(&worker, "PING", false)), "not connected");
}

/// Sends one `Scan` of the root and returns every event until its answer.
fn scan_events(worker: &KvHandle) -> Vec<Event> {
    worker
        .commands
        .send(KvCommand::Scan {
            request_id: QUERY_ID.fetch_add(1, Ordering::Relaxed),
            prefix: String::new(),
        })
        .unwrap();
    let mut events = Vec::new();
    loop {
        let event = worker.events.recv_timeout(QUERY_WITHIN).unwrap();
        let answered = matches!(event, Event::KeysScanned { .. } | Event::ScanFailed { .. });
        events.push(event);
        if answered {
            return events;
        }
    }
}

// The key tree scans on its own: a scan that found the socket dead and left it in the slot failed
// every later command with "Broken pipe", and a scan after the network came back did not reopen.
#[test]
#[ignore]
fn a_scan_on_a_dropped_connection_marks_it_lost_and_the_next_scan_reopens_it() {
    let mut proxy = KillableProxy::start();
    let worker = through(&proxy);

    proxy.kill();
    let failed = scan_events(&worker);
    assert!(
        matches!(failed.as_slice(), [Event::ScanFailed { message, .. }] if message.ends_with(LOST)),
        "the scan does not find the connection lost: {failed:?}"
    );
    assert_silent(&worker, "the failed scan");

    proxy.revive();
    let events = scan_events(&worker);
    assert!(
        matches!(
            events.as_slice(),
            [
                Event::Connected { .. },
                Event::ContextChanged(_),
                Event::KeysScanned { .. }
            ]
        ),
        "the scan after the network came back did not reopen the connection: {events:?}"
    );
}

/// Sends one `Health` and returns the message of the `HealthFailed` that answers it.
fn health_failure(worker: &KvHandle) -> String {
    worker.commands.send(KvCommand::Health).unwrap();
    match worker.events.recv_timeout(QUERY_WITHIN).unwrap() {
        Event::HealthFailed(message) => message,
        other => panic!("the health poll answered {other:?}"),
    }
}

// An idle user's connection is found dead by the health poll first: a poll that left the dead
// socket in its slot failed every later run, and one that reopened kept reconnecting, or closed the
// link, while the network was still down.
#[test]
#[ignore]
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
    let events = run(&worker, "PING", false);
    assert!(
        matches!(events.first(), Some(Event::Connected { .. }))
            && matches!(events.last(), Some(Event::QueryDone { .. })),
        "the run after the network came back did not reopen the connection: {events:?}"
    );
}

// A link the user closed has to stay closed: a lost slot kept across Disconnect reconnected it on
// the next command behind the user's back.
#[test]
#[ignore]
fn disconnecting_a_lost_connection_does_not_reopen_it() {
    let mut proxy = KillableProxy::start();
    let worker = through(&proxy);

    proxy.kill();
    run(&worker, "PING", false);
    worker.commands.send(KvCommand::Disconnect).unwrap();
    assert!(matches!(
        worker.events.recv_timeout(QUERY_WITHIN).unwrap(),
        Event::Disconnected
    ));

    proxy.revive();
    let events = run(&worker, "PING", false);
    assert!(
        matches!(events.as_slice(), [Event::QueryFailed { message, .. }] if message == "not connected"),
        "the closed link reopened: {events:?}"
    );
}

/// Sends an analysis of up to `sample` keys and returns its events up to `QueryDone` or `QueryFailed`.
fn analyse(worker: &KvHandle, sample: usize) -> Vec<Event> {
    worker
        .commands
        .send(KvCommand::Analyse {
            query_id: QUERY_ID.fetch_add(1, Ordering::Relaxed),
            sample,
        })
        .unwrap();
    let mut events = Vec::new();
    loop {
        let event = worker.events.recv_timeout(QUERY_WITHIN).unwrap();
        let ended = matches!(event, Event::QueryDone { .. } | Event::QueryFailed { .. });
        events.push(event);
        if ended {
            return events;
        }
    }
}

/// How many times the scratch server ran `command` (as `INFO commandstats` names it, such as `scan`
/// or `memory|usage`); 0 for a command it never ran.
fn calls(command: &str) -> u64 {
    let client = redis::Client::open(live_server().url()).unwrap();
    let mut con = client.get_connection().unwrap();
    let stats: String = redis::cmd("INFO")
        .arg("commandstats")
        .query(&mut con)
        .unwrap();
    let prefix = format!("cmdstat_{command}:calls=");
    stats
        .lines()
        .find_map(|line| line.strip_prefix(prefix.as_str()))
        .and_then(|rest| rest.split(',').next())
        .and_then(|number| number.parse().ok())
        .unwrap_or(0)
}

/// The number of keys the scratch server holds.
fn dbsize(worker: &KvHandle) -> u64 {
    match run(worker, "DBSIZE", false)
        .iter()
        .find_map(|event| match event {
            Event::Rows { rows, .. } => rows.cell(0, 0).and_then(|cell| cell.parse().ok()),
            _ => None,
        }) {
        Some(size) => size,
        None => panic!("DBSIZE answered no number"),
    }
}

/// The result sets of an analysis by their index.
fn tables(events: Vec<Event>) -> Vec<(usize, osprey::model::result::ResultSet)> {
    events
        .into_iter()
        .filter_map(|event| match event {
            Event::Rows {
                set_index, rows, ..
            } => Some((set_index, rows)),
            _ => None,
        })
        .collect()
}

/// Reads page `from` of `key` as one query and returns its events, which end in `QueryDone` or
/// `QueryFailed`.
fn read_key(worker: &KvHandle, key: &str, kind: &str, from: KeyCursor) -> Vec<Event> {
    read_filtered(worker, key, kind, from, "")
}

/// A page of `key` the server narrows to the entries matching `filter`, a glob as Redis reads a
/// `MATCH`; empty asks for every entry.
fn read_filtered(
    worker: &KvHandle,
    key: &str,
    kind: &str,
    from: KeyCursor,
    filter: &str,
) -> Vec<Event> {
    worker
        .commands
        .send(KvCommand::ReadKey {
            query_id: QUERY_ID.fetch_add(1, Ordering::Relaxed),
            key: key.to_owned(),
            kind: kind.to_owned(),
            from,
            filter: filter.to_owned(),
        })
        .unwrap();

    let mut events = Vec::new();
    loop {
        let event = match worker.events.recv_timeout(QUERY_WITHIN) {
            Ok(event) => event,
            Err(RecvTimeoutError::Timeout) => panic!("no answer for {key}"),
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

/// The cells of column `column` of the rows a key read shipped.
fn page_cells(events: &[Event], column: usize) -> Vec<String> {
    events
        .iter()
        .flat_map(|event| match event {
            Event::Rows { rows, .. } => (0..rows.row_count())
                .map(|row| rows.cell(row, column).unwrap_or("<nil>").to_owned())
                .collect::<Vec<_>>(),
            _ => Vec::new(),
        })
        .collect()
}

/// How many result sets a key read opened. Only the page that starts one may: a page that opens a
/// set of its own shows up beside the one already on screen instead of appending to it.
fn set_opens(events: &[Event]) -> usize {
    events
        .iter()
        .filter(|event| matches!(event, Event::ResultStarted { .. }))
        .count()
}

/// What a key read left for the next page: the entries its page carried, what the key holds, and
/// where the page after that starts.
fn page_state(events: &[Event]) -> (u64, Option<u64>, Option<KeyCursor>) {
    events
        .iter()
        .find_map(|event| match event {
            Event::KeyPage {
                entries,
                total,
                next,
                ..
            } => Some((*entries, *total, next.clone())),
            _ => None,
        })
        .expect("the page reported no paging state")
}

/// What a key read said about the key itself: its type, count, expiry, weight and encoding. None
/// when the read brought no header, which only a page after the first may.
fn header_of(events: &[Event]) -> Option<KeyHeader> {
    events.iter().find_map(|event| match event {
        Event::KeyHeader { header, .. } => Some(header.clone()),
        _ => None,
    })
}

/// The columns of the set a key read opened.
fn columns_of(events: &[Event]) -> Vec<String> {
    events
        .iter()
        .find_map(|event| match event {
            Event::ResultStarted { columns, .. } => {
                Some(columns.iter().map(|column| column.name.clone()).collect())
            }
            _ => None,
        })
        .expect("the read opened no set")
}

/// Asks the Redis thread who reads one group of a stream key: its answer, or the server's own words
/// when the group is not there.
fn consumers_of(worker: &KvHandle, key: &str, group: &str) -> Result<Vec<StreamConsumer>, String> {
    let request_id = QUERY_ID.fetch_add(1, Ordering::Relaxed);
    worker
        .commands
        .send(KvCommand::KeyConsumers {
            request_id,
            key: key.to_owned(),
            group: group.to_owned(),
        })
        .unwrap();
    match worker.events.recv_timeout(QUERY_WITHIN) {
        Ok(Event::KeyConsumers {
            request_id: id,
            group: named,
            consumers,
        }) => {
            assert_eq!(id, request_id, "the answer belongs to the read that asked");
            assert_eq!(named, group, "the answer names the group it is about");
            Ok(consumers)
        }
        Ok(Event::KeyConsumersFailed { message, .. }) => Err(message),
        Ok(other) => panic!("the readers were answered by {other:?}"),
        Err(error) => panic!("the readers never answered: {error}"),
    }
}

// The largest key of a test set has to head the top-keys table, whatever order SCAN lists keys in,
// and a key with an expiry has to show its seconds while one without shows "none": a TTL of -1
// read as a number would empty the keys-without-TTL table.
#[test]
#[ignore]
fn the_largest_key_of_a_test_set_ranks_first_in_the_analysis() {
    let worker = connected(|_| {});
    let prefix = "osprey-test:analyse:";
    let big = format!("{prefix}big");
    let expiring = format!("{prefix}expiring");
    seed(&worker, prefix, 30);
    run(
        &worker,
        &format!("SETRANGE {big} 200000 x\nSETRANGE {expiring} 100000 x\nEXPIRE {expiring} 1000"),
        true,
    );

    let found = tables(analyse(&worker, 10_000));
    unseed(&worker, prefix, 30);
    clear(&worker, &[big.as_str(), expiring.as_str()]);

    let top = &found.iter().find(|(index, _)| *index == 2).unwrap().1;
    assert_eq!(top.cell(0, 1), Some(big.as_str()));
    assert_eq!(top.cell(0, 4), Some("none"));
    assert_eq!(top.cell(1, 1), Some(expiring.as_str()));
    let seconds: u64 = top.cell(1, 4).unwrap().parse().unwrap();
    assert!((1..=1000).contains(&seconds), "{seconds} seconds to live");
    let without_ttl = &found.iter().find(|(index, _)| *index == 4).unwrap().1;
    assert_eq!(without_ttl.cell(0, 1), Some(big.as_str()));
}

// A sample smaller than the keyspace has to say "N of M keys" and that totals are extrapolated, has
// to stop at N keys, and has to scan: a `KEYS *` would give the same tables but block a shared server.
#[test]
#[ignore]
fn a_sample_smaller_than_the_keyspace_is_stated_and_scans_instead_of_keys() {
    let worker = connected(|_| {});
    let prefix = "osprey-test:sampled:";
    seed(&worker, prefix, 30);
    let (scans, keys) = (calls("scan"), calls("keys"));

    let found = tables(analyse(&worker, 10));
    let (scanned, keyed) = (calls("scan"), calls("keys"));
    let size = dbsize(&worker);
    unseed(&worker, prefix, 30);

    let summary = &found.iter().find(|(index, _)| *index == 0).unwrap().1;
    assert!(summary.cell(0, 1).unwrap().contains("extrapolated"));
    assert_eq!(
        summary.cell(1, 1),
        Some(format!("10 of {size} keys").as_str())
    );
    assert!(scanned > scans, "the analysis did not SCAN");
    assert_eq!(keyed, keys, "the analysis sent KEYS");
}

// The flag is read between SCAN rounds and between pipelines: an analysis stopped once it is under
// way has to fail with "cancelled" and stop asking the server what keys weigh, instead of reporting
// a part of the keyspace as if it were all of it.
#[test]
#[ignore]
fn a_cancelled_analysis_reports_cancelled_and_stops_asking() {
    let worker = connected(|_| {});
    let prefix = "osprey-test:cancelled-analysis:";
    seed(&worker, prefix, SEED_LIMIT);
    let (scans, weighed) = (calls("scan"), calls("memory|usage"));

    // The worker clears the flag when the analysis starts, so the flag goes up only once its first
    // SCAN has gone out.
    let answered = Arc::new(AtomicBool::new(false));
    let raising = {
        let cancel = Arc::clone(&worker.cancel);
        let answered = Arc::clone(&answered);
        std::thread::spawn(move || {
            while calls("scan") == scans && !answered.load(Ordering::Relaxed) {
                std::hint::spin_loop();
            }
            while !answered.load(Ordering::Relaxed) {
                cancel.store(true, Ordering::Relaxed);
                std::hint::spin_loop();
            }
        })
    };
    let events = analyse(&worker, 10_000);
    answered.store(true, Ordering::Relaxed);
    raising.join().unwrap();
    let asked = calls("memory|usage") - weighed;
    unseed(&worker, prefix, SEED_LIMIT);

    assert_eq!(failure(&events), "cancelled");
    assert!(asked < 10_000, "{asked} keys were weighed after the cancel");
}

// An analysis is a command that reopens a lost connection like a run or a scan: one that left the
// dead socket in its slot failed every later command, and one that never reopened stayed failed.
#[test]
#[ignore]
fn an_analysis_on_a_dropped_connection_marks_it_lost_and_the_next_one_reopens_it() {
    let mut proxy = KillableProxy::start();
    let worker = through(&proxy);

    proxy.kill();
    let failed = analyse(&worker, 100);
    assert!(
        failure(&failed).ends_with(LOST),
        "the analysis does not find the connection lost: {failed:?}"
    );

    proxy.revive();
    let events = analyse(&worker, 100);
    assert!(
        matches!(
            events.as_slice(),
            [
                Event::Connected { .. },
                Event::ContextChanged(_),
                ..,
                Event::QueryDone { .. }
            ]
        ),
        "the analysis after the network came back did not reopen the connection: {events:?}"
    );
}

// Test connection to a Redis server shows the version its INFO reports.
#[test]
#[ignore]
fn test_connection_shows_the_version() {
    use osprey::conn::config::ConnConfig;
    use osprey::conn::probe::test_connection;
    use osprey::store::profiles::Kind;

    let server = live_server();
    let line = test_connection(
        Kind::Redis,
        &ConnConfig {
            host: server.host,
            port: server.port,
            password: server.password,
            ..ConnConfig::default()
        },
    )
    .expect("the test server answers");
    assert!(line.starts_with("Connected: Redis "), "{line}");
}

// A hash of 2 500 fields is read in pages: `HGETALL` of a million fields blocks the server the way
// `KEYS` does, and a scan that hands back the same field twice shows that row twice while the rest
// of the hash stays hidden.
#[test]
#[ignore]
fn a_big_hash_is_read_in_pages_that_together_hold_every_field_once() {
    let worker = connected(|_| {});
    let key = "osprey-test:paged-hash:row";
    clear(&worker, &[key]);

    let mut seed = format!("HSET {key}");
    for n in 0..KEY_ENTRIES {
        let _ = write!(seed, " f{n} v{n}");
    }
    assert!(
        matches!(
            run(&worker, &seed, true).last(),
            Some(Event::QueryDone { .. })
        ),
        "{KEY_ENTRIES} fields did not go in"
    );

    let events = read_key(&worker, key, "hash", KeyCursor::Start);
    assert_eq!(set_opens(&events), 1, "the first read opens the set");
    let (entries, total, mut next) = page_state(&events);
    let page = page_cells(&events, 0);
    assert!(!page.is_empty(), "the first page read nothing");
    assert!(
        page.len() < KEY_ENTRIES,
        "the first page read the whole hash: {} fields",
        page.len()
    );
    assert_eq!(
        total,
        Some(KEY_ENTRIES as u64),
        "HLEN says what the hash holds"
    );
    assert_eq!(entries as usize, page.len(), "the page counted its fields");
    let mut fields = page;
    let mut pages = 1;

    while let Some(cursor) = next {
        let KeyCursor::Scan(cursor) = cursor else {
            panic!("a hash pages on a scan cursor, not {cursor:?}");
        };
        assert_ne!(
            cursor, 0,
            "the cursor that ends a scan is no page to ask for"
        );
        let events = read_key(&worker, key, "hash", KeyCursor::Scan(cursor));
        assert_eq!(
            set_opens(&events),
            0,
            "a page after the first appends to the set on screen"
        );
        let (entries, _, more) = page_state(&events);
        let page = page_cells(&events, 0);
        assert_eq!(entries as usize, page.len(), "the page counted its fields");
        fields.extend(page);
        next = more;
        pages += 1;
    }

    let mut once = fields.clone();
    once.sort();
    once.dedup();
    assert!(pages > 1, "one page of {KEY_ENTRIES} fields is not a page");
    assert_eq!(fields.len(), KEY_ENTRIES, "the pages showed a field twice");
    assert_eq!(once.len(), KEY_ENTRIES, "a field of the hash never came");

    clear(&worker, &[key]);
}

// A 3 MiB string is not read whole: the grid gets its first megabyte and the paging says what the
// key holds, so a value that is cut short is known to be cut short.
#[test]
#[ignore]
fn a_three_mebyte_string_shows_its_first_megabyte_and_its_size() {
    let worker = connected(|_| {});
    let key = "osprey-test:paged-string:blob";
    clear(&worker, &[key]);
    assert!(
        matches!(
            run(
                &worker,
                &format!("SET {key} {}", "x".repeat(3 * MEBYTE)),
                true
            )
            .last(),
            Some(Event::QueryDone { .. })
        ),
        "the 3 MiB value did not go in"
    );

    let events = read_key(&worker, key, "string", KeyCursor::Start);
    let cells = page_cells(&events, 0);
    let (entries, total, next) = page_state(&events);
    assert_eq!(cells.len(), 1, "a string is one value");
    assert_eq!(
        cells[0].chars().count(),
        MEBYTE,
        "the grid shows the first megabyte of it"
    );
    assert_eq!(
        total,
        Some(3 * MEBYTE as u64),
        "STRLEN says how large the value is"
    );
    assert_eq!(
        entries as usize, MEBYTE,
        "the page counted the bytes it read"
    );
    assert_eq!(next, None, "a string has no next page");

    clear(&worker, &[key]);
}

// A list of 2 500 elements shows a thousand of them, and two more windows reach its end: a window
// that starts over reads the same thousand again, and an `index` that counts from 1 per page numbers
// two different elements the same.
#[test]
#[ignore]
fn a_big_list_pages_its_windows_to_the_end() {
    let worker = connected(|_| {});
    let key = "osprey-test:paged-list:queue";
    clear(&worker, &[key]);
    let mut seed = format!("RPUSH {key}");
    for n in 0..KEY_ENTRIES {
        let _ = write!(seed, " v{n}");
    }
    assert!(
        matches!(
            run(&worker, &seed, true).last(),
            Some(Event::QueryDone { .. })
        ),
        "{KEY_ENTRIES} elements did not go in"
    );

    let mut numbers = Vec::new();
    let mut values = Vec::new();
    let mut from = KeyCursor::Start;
    let mut pages = 0;
    loop {
        let events = read_key(&worker, key, "list", from);
        assert_eq!(
            set_opens(&events),
            usize::from(pages == 0),
            "only the page that starts the read opens a set"
        );
        let (entries, total, next) = page_state(&events);
        let page = page_cells(&events, 1);
        if pages == 0 {
            assert_eq!(page.len(), PAGE, "a list of {KEY_ENTRIES} shows a thousand");
        }
        assert_eq!(
            entries as usize,
            page.len(),
            "the page counted its elements"
        );
        assert_eq!(
            total,
            Some(KEY_ENTRIES as u64),
            "LLEN says what the list holds"
        );
        numbers.extend(
            page_cells(&events, 0)
                .into_iter()
                .map(|cell| cell.parse::<usize>().expect("an element index")),
        );
        values.extend(page);
        pages += 1;
        match next {
            None => break,
            Some(KeyCursor::Index(index)) => from = KeyCursor::Index(index),
            Some(other) => panic!("a list pages on an index, not {other:?}"),
        }
    }

    assert_eq!(
        pages, 3,
        "a thousand at a time reaches {KEY_ENTRIES} in three"
    );
    assert_eq!(
        numbers,
        (0..KEY_ENTRIES).collect::<Vec<_>>(),
        "the index of a window is the element's place in the list, counted from 0"
    );
    assert_eq!(
        values.len(),
        KEY_ENTRIES,
        "an element of the list never came"
    );

    clear(&worker, &[key]);
}

// A set of 2 500 members is read in `SSCAN` pages: a page counted as field/value pairs (the way a
// hash page is) halves `shown of total`, and a scan that asks for cursor 0 again shows the same
// members for ever.
#[test]
#[ignore]
fn a_big_set_is_read_in_pages_that_together_hold_every_member_once() {
    let worker = connected(|_| {});
    let key = "osprey-test:paged-set:members";
    clear(&worker, &[key]);

    let mut seed = format!("SADD {key}");
    for n in 0..KEY_ENTRIES {
        let _ = write!(seed, " m{n}");
    }
    assert!(
        matches!(
            run(&worker, &seed, true).last(),
            Some(Event::QueryDone { .. })
        ),
        "{KEY_ENTRIES} members did not go in"
    );

    let events = read_key(&worker, key, "set", KeyCursor::Start);
    assert_eq!(set_opens(&events), 1, "the first read opens the set");
    let (entries, total, mut next) = page_state(&events);
    let page = page_cells(&events, 0);
    assert!(!page.is_empty(), "the first page read nothing");
    assert!(
        page.len() < KEY_ENTRIES,
        "the first page read the whole set: {} members",
        page.len()
    );
    assert_eq!(
        total,
        Some(KEY_ENTRIES as u64),
        "SCARD says what the set holds"
    );
    assert_eq!(
        entries as usize,
        page.len(),
        "a set page counts members, not pairs"
    );
    let mut members = page;

    while let Some(cursor) = next {
        let KeyCursor::Scan(cursor) = cursor else {
            panic!("a set pages on a scan cursor, not {cursor:?}");
        };
        assert_ne!(
            cursor, 0,
            "the cursor that ends a scan is no page to ask for"
        );
        let events = read_key(&worker, key, "set", KeyCursor::Scan(cursor));
        assert_eq!(
            set_opens(&events),
            0,
            "a page after the first appends to the set on screen"
        );
        let (entries, _, more) = page_state(&events);
        let page = page_cells(&events, 0);
        assert_eq!(
            entries as usize,
            page.len(),
            "a set page counts members, not pairs"
        );
        members.extend(page);
        next = more;
    }

    let mut once = members.clone();
    once.sort();
    once.dedup();
    assert_eq!(
        members.len(),
        KEY_ENTRIES,
        "the pages showed a member twice"
    );
    assert_eq!(once.len(), KEY_ENTRIES, "a member of the set never came");

    clear(&worker, &[key]);
}

// A set of 5 000 members narrowed to `sess-a*`: the server picks which members the read carries,
// so the ones a scan only reaches on a later round still come — filtering the members of the first
// page locally answers with the matches that happen to sit in its first thousand.
#[test]
#[ignore]
fn a_filtered_set_reads_only_the_members_the_server_matches() {
    const MEMBERS: usize = 5_000;
    /// One member in ten starts with `sess-a`, spread over the whole keyspace of the set.
    const MATCHES: usize = MEMBERS / 10;

    let worker = connected(|_| {});
    let key = "osprey-test:filtered-set:members";
    clear(&worker, &[key]);

    let mut seed = format!("SADD {key}");
    for n in 0..MEMBERS {
        let member = if n % 10 == 0 {
            format!("sess-a{n}")
        } else {
            format!("sess-b{n}")
        };
        let _ = write!(seed, " {member}");
    }
    assert!(
        matches!(
            run(&worker, &seed, true).last(),
            Some(Event::QueryDone { .. })
        ),
        "{MEMBERS} members did not go in"
    );

    let mut members = Vec::new();
    let mut from = KeyCursor::Start;
    let mut pages = 0;
    loop {
        let events = read_filtered(&worker, key, "set", from, "sess-a*");
        let (entries, total, next) = page_state(&events);
        let page = page_cells(&events, 0);
        assert_eq!(
            total,
            Some(MEMBERS as u64),
            "SCARD still counts the whole set, not the filter"
        );
        assert_eq!(
            entries as usize,
            page.len(),
            "a filtered page counts members"
        );
        assert!(
            page.len() < MATCHES,
            "the filter came back with the whole of itself in one page: {} members",
            page.len()
        );
        members.extend(page);
        pages += 1;
        match next {
            None => break,
            Some(KeyCursor::Scan(cursor)) => from = KeyCursor::Scan(cursor),
            Some(other) => panic!("a set pages on a scan cursor, not {other:?}"),
        }
    }
    assert!(pages > 1, "one page held every match: {pages} pages");
    assert!(
        members.iter().all(|member| member.starts_with("sess-a")),
        "a member the filter does not match came back: {members:?}"
    );

    let mut once = members.clone();
    once.sort();
    once.dedup();
    assert_eq!(
        once.len(),
        MATCHES,
        "{} of the {} matching members came back",
        once.len(),
        MATCHES
    );

    clear(&worker, &[key]);
}

// A zset of 2 500 members pages by index window: the flat member/score reply counts as half its
// cells, and a window that starts over or skips one shows a member twice or loses it — with a score
// that belongs to another member beside it.
#[test]
#[ignore]
fn a_big_zset_pages_its_windows_with_each_score_by_its_member() {
    let worker = connected(|_| {});
    let key = "osprey-test:paged-zset:ranking";
    clear(&worker, &[key]);

    let mut seed = format!("ZADD {key}");
    for n in 0..KEY_ENTRIES {
        let _ = write!(seed, " {n} m{n}");
    }
    assert!(
        matches!(
            run(&worker, &seed, true).last(),
            Some(Event::QueryDone { .. })
        ),
        "{KEY_ENTRIES} members did not go in"
    );

    let mut rows: Vec<(String, String)> = Vec::new();
    let mut from = KeyCursor::Start;
    let mut pages = 0;
    loop {
        let events = read_key(&worker, key, "zset", from);
        assert_eq!(
            set_opens(&events),
            usize::from(pages == 0),
            "only the page that starts the read opens a set"
        );
        let (entries, total, next) = page_state(&events);
        let members = page_cells(&events, 0);
        let scores = page_cells(&events, 1);
        assert_eq!(
            total,
            Some(KEY_ENTRIES as u64),
            "ZCARD says what the zset holds"
        );
        assert_eq!(
            entries as usize,
            members.len(),
            "a zset page counts members, not the cells they are sent in"
        );
        assert_eq!(members.len(), scores.len(), "a member lost its score cell");
        if pages == 0 {
            // a ranking read from its lowest score puts its top on the last page: the first page
            // holds the highest score of the zset.
            let top = format!("m{}", KEY_ENTRIES - 1);
            assert_eq!(
                members.first().map(String::as_str),
                Some(top.as_str()),
                "the first page of a ranking starts at its highest score"
            );
            assert_eq!(
                scores.first().map(String::as_str),
                Some("2499"),
                "and carries the highest score with it"
            );
        }
        rows.extend(members.into_iter().zip(scores));
        pages += 1;
        match next {
            None => break,
            Some(KeyCursor::Index(index)) => from = KeyCursor::Index(index),
            Some(other) => panic!("a zset pages on an index, not {other:?}"),
        }
    }

    assert_eq!(
        pages, 3,
        "a thousand at a time reaches {KEY_ENTRIES} in three"
    );
    let mut once = rows.clone();
    once.sort();
    once.dedup();
    assert_eq!(rows.len(), KEY_ENTRIES, "a member came twice");
    assert_eq!(once.len(), KEY_ENTRIES, "a member never came");
    assert!(
        rows.iter()
            .all(|(member, score)| member[1..].parse::<f64>() == score.parse::<f64>()),
        "a member carries the score of another member: {rows:?}"
    );

    clear(&worker, &[key]);
}

// A stream of 2 500 entries pages below its oldest entry shown: a range that starts at that id
// again shows the entry twice, and one that starts a window too low hides the entries between.
#[test]
#[ignore]
fn a_big_stream_pages_below_its_oldest_entry() {
    let worker = connected(|_| {});
    let key = "osprey-test:paged-stream:log";
    clear(&worker, &[key]);
    let mut seed = String::new();
    for n in 0..KEY_ENTRIES {
        let _ = writeln!(seed, "XADD {key} 1-{n} f v{n}");
    }
    assert!(
        matches!(
            run(&worker, &seed, true).last(),
            Some(Event::QueryDone { .. })
        ),
        "{KEY_ENTRIES} entries did not go in"
    );

    let mut ids = Vec::new();
    let mut from = KeyCursor::Start;
    let mut pages = 0;
    loop {
        let events = read_key(&worker, key, "stream", from);
        assert_eq!(
            set_opens(&events),
            usize::from(pages == 0),
            "only the page that starts the read opens a set"
        );
        let (entries, total, next) = page_state(&events);
        let page = page_cells(&events, 1);
        assert_eq!(
            total,
            Some(KEY_ENTRIES as u64),
            "XLEN says what the stream holds"
        );
        assert_eq!(
            entries as usize,
            page.len(),
            "a page counts entries, and the timeline holds one row per entry"
        );
        ids.extend(page);
        pages += 1;
        match next {
            None => break,
            Some(cursor @ KeyCursor::Stream(_)) => from = cursor,
            Some(other) => panic!("a stream pages on an entry id, not {other:?}"),
        }
    }

    let mut once = ids.clone();
    once.sort();
    once.dedup();
    assert_eq!(ids.len(), KEY_ENTRIES, "an entry came twice");
    assert_eq!(once.len(), KEY_ENTRIES, "an entry never came");

    clear(&worker, &[key]);
}

// A stream key opens as a timeline: its entries newest first, the time of each one read from the
// milliseconds its id carries, and the groups that read it with what they hold unacknowledged. Shaped
// field by row an entry of two fields takes two rows, and without the groups a reader that stopped is
// invisible.
#[test]
#[ignore]
fn a_stream_key_opens_as_a_timeline_with_the_groups_that_read_it() {
    let worker = connected(|_| {});

    let events = read_key(&worker, "shop:events", "stream", KeyCursor::Start);

    assert_eq!(
        columns_of(&events),
        ["time", "id", "type", "order"],
        "time and id, then the fields the entries hold"
    );
    assert_eq!(
        page_cells(&events, 1),
        ["1700000000300-1", "1700000000200-1", "1700000000100-1"],
        "a timeline starts at its newest entry"
    );
    assert_eq!(
        page_cells(&events, 2),
        ["order.shipped", "order.paid", "order.created"],
        "every entry keeps its own type"
    );
    assert_eq!(
        page_cells(&events, 3),
        ["ORD-1003", "ORD-1002", "ORD-1001"],
        "every entry keeps its own order"
    );
    let times = page_cells(&events, 0);
    assert_eq!(times.len(), 3, "every entry gets a time");
    for (id, shown) in page_cells(&events, 1).iter().zip(&times) {
        let ms = id.split('-').next().expect("an id carries its ms");
        let back = chrono::NaiveDateTime::parse_from_str(shown, "%Y-%m-%d %H:%M:%S%.3f")
            .expect("the time reads as a local date and time")
            .and_local_timezone(chrono::Local)
            .single()
            .expect("one moment in the local zone")
            .timestamp_millis();
        assert_eq!(
            back,
            ms.parse::<i64>().expect("the ms of an id is a number"),
            "{shown} is not the time of {id}"
        );
    }

    let header = header_of(&events).expect("opening a key reads its header");
    assert_eq!(header.length, Some(3), "XLEN counts the entries");
    assert_eq!(
        header.groups,
        [StreamGroup {
            name: "billing".to_owned(),
            pending: 1,
            consumers: 1,
            lag: Some(2),
        }],
        "billing holds one entry its reader has not acknowledged"
    );
}

// The readers of a group answer the group that was asked for: read from another group, or answered
// empty for a group the key does not have, the pane tells the user a reader is idle when there is no
// reader at all.
#[test]
#[ignore]
fn the_readers_of_a_stream_group_answer_the_group_that_was_asked_for() {
    let worker = connected(|_| {});

    let readers =
        consumers_of(&worker, "shop:events", "billing").expect("billing reads the fixture stream");
    assert_eq!(readers.len(), 1, "the fixture stream has one reader");
    assert_eq!(readers[0].name, "worker-1");
    assert_eq!(
        readers[0].pending, 1,
        "it holds the entry it never acknowledged"
    );

    let message = consumers_of(&worker, "shop:events", "shipping")
        .expect_err("no such group reads the fixture stream");
    assert!(
        message.contains("NOGROUP"),
        "the server's own words: {message}"
    );
}

// The stream tab looks without touching: an `XREADGROUP` would take entries out of the stream into a
// consumer of the app's own, and `XPENDING` or `XACK` would speak for the reader it came to watch.
#[test]
#[ignore]
fn a_stream_tab_reads_a_stream_without_touching_it() {
    let key = "osprey-test:quiet-stream:log";
    let seeder = connected(|_| {});
    clear(&seeder, &[key]);
    for line in [
        format!("XADD {key} 1700000000100-1 type order.created"),
        format!("XGROUP CREATE {key} billing 0"),
        format!("XREADGROUP GROUP billing worker-1 COUNT 1 STREAMS {key} >"),
    ] {
        let events = run(&seeder, &line, true);
        assert!(
            matches!(events.last(), Some(Event::QueryDone { .. })),
            "{line}: {}",
            failure(&events)
        );
    }
    drop(seeder);

    let proxy = RecordingProxy::start();
    let port = proxy.port;
    let worker = connected(|cfg| {
        cfg.host = "127.0.0.1".to_owned();
        cfg.port = port;
    });

    read_key(&worker, key, "stream", KeyCursor::Start);
    consumers_of(&worker, key, "billing").expect("billing reads the stream");

    let mut sent: Vec<String> = proxy
        .commands()
        .into_iter()
        .filter(|command| command.starts_with('X'))
        .collect();
    sent.sort();
    let named = key.to_uppercase();
    assert_eq!(
        sent,
        [
            "XINFO CONSUMERS".to_owned(),
            "XINFO GROUPS".to_owned(),
            format!("XLEN {named}"),
            format!("XREVRANGE {named}"),
        ],
        "the stream tab sends no other stream command"
    );

    clear(&worker, &[key]);
}

// A key whose kind the tree has not learned yet is asked what it is: guessing a read for an unknown
// kind gets a WRONGTYPE error and an empty grid.
#[test]
#[ignore]
fn a_key_of_an_unknown_kind_shows_its_type() {
    let worker = connected(|_| {});
    let key = "osprey-test:unknown-kind:row";
    clear(&worker, &[key]);
    run(&worker, &format!("HSET {key} name ada"), true);

    let events = read_key(&worker, key, "", KeyCursor::Start);

    assert_eq!(
        page_cells(&events, 0),
        ["hash"],
        "the grid says what the key is"
    );
    assert_eq!(page_state(&events).2, None, "TYPE has no next page");
    clear(&worker, &[key]);
}

// The row above the value is what the user reads first, so every figure in it has to be the
// server's own: a count read from the wrong command, a `-1` shown as a countdown, or an encoding
// guessed from the type instead of asked for, puts a lie above a true grid.
#[test]
#[ignore]
fn the_header_of_a_fixture_hash_says_what_it_holds_and_how_it_is_stored() {
    let worker = connected(|_| {});

    let events = read_key(&worker, "shop:customer:1", "hash", KeyCursor::Start);
    let header = header_of(&events).expect("opening a key reads its header");

    assert_eq!(header.key, "shop:customer:1", "the header is about the key");
    assert_eq!(header.kind, "hash", "the type the key was opened as");
    assert_eq!(header.length, Some(2), "HLEN counts the fields");
    assert_eq!(header.ttl, Ttl::Never, "a fixture key has no expiry");
    assert!(
        header.memory.is_some_and(|bytes| bytes > 0),
        "MEMORY USAGE weighs the key: {:?}",
        header.memory
    );
    assert_eq!(
        header.encoding.as_deref(),
        Some("listpack"),
        "a small hash is stored as a listpack"
    );
}

// A key the test gives a minute to live has to show between 50 and 60 seconds of it: `PTTL` read as
// whole seconds, or its `-1` read as a countdown, puts the wrong number in the pill.
#[test]
#[ignore]
fn a_key_set_to_expire_in_a_minute_shows_its_time_left() {
    let worker = connected(|_| {});
    let key = "osprey-test:header:expiring";
    clear(&worker, &[key]);
    run(&worker, &format!("SET {key} v PX 60000"), true);

    let events = read_key(&worker, key, "string", KeyCursor::Start);
    let header = header_of(&events).expect("opening a key reads its header");

    assert_eq!(
        header.length,
        Some(1),
        "STRLEN counts the bytes of the value"
    );
    match header.ttl {
        Ttl::Left(ms) => assert!(
            (50_000..=60_000).contains(&ms),
            "{ms} ms is not the minute the key was given",
        ),
        other => panic!("a key set with PX 60000 does not report {other:?}"),
    }

    clear(&worker, &[key]);
}

// A login that may not weigh a key still gets the rest of its header: the pipeline keeps an error
// reply in the slot of the command that got it instead of failing the read, which is what the `n/a`
// pill rests on. A pipeline that turned one refusal into a failed query would leave the tab with no
// row at all, and every test over hand-built replies would stay green.
#[test]
#[ignore]
fn a_login_that_may_not_weigh_a_key_still_gets_the_rest_of_its_header() {
    let admin = connected(|_| {});
    let key = "osprey-test:acl-header:row";
    let user = "osprey-test-noperm";
    let password = live_server().password;
    clear(&admin, &[key]);

    let grant = format!(
        "ACL SETUSER {user} on >{password} ~* -@all +HSCAN +HLEN +PTTL +TYPE +INFO +CLIENT"
    );
    assert!(
        matches!(
            run(&admin, &grant, true).last(),
            Some(Event::QueryDone { .. })
        ),
        "{user} was not made: a scratch server without ACL cannot run this test"
    );
    run(&admin, &format!("HSET {key} name ada"), true);

    let worker = connected(|cfg| {
        cfg.user = user.to_owned();
        cfg.password.clone_from(&password);
    });
    let events = read_key(&worker, key, "hash", KeyCursor::Start);
    let header = header_of(&events).expect("opening a key reads its header");

    assert_eq!(header.length, Some(1), "HLEN is allowed for this login");
    assert_eq!(header.ttl, Ttl::Never, "PTTL is allowed for this login");
    assert_eq!(
        header.memory, None,
        "MEMORY USAGE is refused for this login"
    );
    assert_eq!(
        header.encoding, None,
        "OBJECT ENCODING is refused for this login"
    );
    assert_eq!(
        (page_cells(&events, 0), page_cells(&events, 1)),
        (vec!["name".to_owned()], vec!["ada".to_owned()]),
        "the value is read anyway"
    );

    run(&admin, &format!("ACL DELUSER {user}"), true);
    clear(&admin, &[key]);
}

// The header belongs to the read that opens the key: a page that asked for it again would send four
// commands per page for a row that is already on screen, and a page that shipped one would replace
// the row above the value halfway through a read.
#[test]
#[ignore]
fn a_later_page_of_a_key_brings_no_header() {
    let worker = connected(|_| {});
    let key = "osprey-test:header-pages:row";
    clear(&worker, &[key]);

    let mut seed = format!("HSET {key}");
    for n in 0..KEY_ENTRIES {
        let _ = write!(seed, " f{n} v{n}");
    }
    assert!(
        matches!(
            run(&worker, &seed, true).last(),
            Some(Event::QueryDone { .. })
        ),
        "{KEY_ENTRIES} fields did not go in"
    );

    let first = read_key(&worker, key, "hash", KeyCursor::Start);
    let cursor = match page_state(&first).2 {
        Some(cursor @ KeyCursor::Scan(_)) => cursor,
        other => panic!("a hash of {KEY_ENTRIES} fields does not leave a scan cursor: {other:?}"),
    };
    assert_eq!(
        header_of(&first).map(|header| header.length),
        Some(Some(KEY_ENTRIES as u64)),
        "the read that opens the key brings its header"
    );

    let second = read_key(&worker, key, "hash", cursor);
    assert_eq!(
        page_state(&second).1,
        Some(KEY_ENTRIES as u64),
        "the next page still knows what the key holds"
    );
    assert!(
        header_of(&second).is_none(),
        "a page after the first asks for no header"
    );

    clear(&worker, &[key]);
}

// The folder of hashes the key tree lists opens as one table: a row per key and every field the
// folder shares in a column of its own. A table built from `HGETALL` per key reads fields no row of
// the folder shows, and one set per key buries the table under fifty result tabs.
#[test]
#[ignore]
fn a_folder_of_hashes_opens_as_one_table() {
    let worker = connected(|_| {});
    let (found, complete) = scan(&worker, "shop:customer:");
    assert!(complete, "the fixture folder is scanned whole");
    // the tree hands its folder in key order and the read keeps the order it is given: the rows of
    // the table are the rows of the tree, so a read that sorted or shuffled them would put the table
    // out of step with the folder it came from. Reversed here, so the assertion says that and not
    // "the scan happened to answer in order".
    let mut keys: Vec<String> = found.iter().map(|item| item.name.clone()).collect();
    keys.sort();
    keys.reverse();
    assert_eq!(keys.len(), 50, "the fixture folder holds 50 customers");

    let events = read_folder(&worker, &keys);

    assert_eq!(columns_of(&events), ["key", "name", "city"]);
    assert_eq!(set_opens(&events), 1, "the folder is one table");
    let rows = page_cells(&events, 0);
    assert_eq!(
        rows, keys,
        "one row per key, in the order the folder gave them"
    );
    let at = rows
        .iter()
        .position(|key| key == "shop:customer:1")
        .expect("customer 1 is a row of the folder");
    assert_eq!(page_cells(&events, 1)[at], "Klant 1");
    assert_eq!(page_cells(&events, 2)[at], "Antwerpen");
}

// A folder larger than the table is read to its limit and no further: 450 hashes cost 200 bounded
// `HSCAN`s and nothing else. Reading every key of the folder, or asking a hash for all of its
// fields, is the unbounded read the key tree exists to keep out of a menu entry.
#[test]
#[ignore]
fn a_folder_of_four_hundred_and_fifty_hashes_is_read_as_two_hundred_bounded_scans() {
    const FOLDER: usize = 450;
    let prefix = "osprey-test:folder-table:customer:";
    let seeder = connected(|_| {});
    unseed_hashes(&seeder, prefix, FOLDER);
    seed_hashes(&seeder, prefix, FOLDER);
    drop(seeder);

    let proxy = RecordingProxy::start();
    let port = proxy.port;
    let worker = connected(|cfg| {
        cfg.host = "127.0.0.1".to_owned();
        cfg.port = port;
    });
    let keys: Vec<String> = (0..FOLDER).map(|n| format!("{prefix}{n}")).collect();

    let events = read_folder(&worker, &keys);

    assert_eq!(
        page_cells(&events, 0).len(),
        FOLDER_KEYS,
        "the table holds its limit of the folder"
    );
    // what the connection costs to open is not part of the read: the login, the version the worker
    // asks for and the client library's own handshake
    let sent: Vec<String> = proxy
        .commands()
        .into_iter()
        .filter(|command| {
            !(command.starts_with("AUTH")
                || command.starts_with("INFO")
                || command.starts_with("CLIENT"))
        })
        .collect();
    assert_eq!(
        sent.len(),
        FOLDER_KEYS,
        "one read per key the table shows, and no other command"
    );
    assert!(
        sent.iter().all(|command| command.starts_with("HSCAN ")),
        "the folder read sends nothing but bounded scans: {} of them",
        sent.len()
    );

    unseed_hashes(&worker, prefix, FOLDER);
}

// The tree lists a folder by its keys, not by what they turned out to be: a key that is no hash, or
// went away between the scan and the click, costs its own row and not the table of the folder. One
// error reply that failed the pipeline left the user with no table at all.
#[test]
#[ignore]
fn a_folder_table_keeps_a_key_that_is_no_hash() {
    let keys = [
        "osprey-test:folder-table:mixed:1".to_owned(),
        "osprey-test:folder-table:mixed:2".to_owned(),
        "osprey-test:folder-table:mixed:3".to_owned(),
    ];
    let worker = connected(|_| {});
    clear(
        &worker,
        &keys.iter().map(String::as_str).collect::<Vec<_>>(),
    );
    for line in [
        format!("HSET {} name \"Klant 1\" city Antwerpen", keys[0]),
        format!("SET {} nothing", keys[1]),
        format!("HSET {} name \"Klant 2\" city Gent", keys[2]),
    ] {
        assert!(
            matches!(
                run(&worker, &line, true).last(),
                Some(Event::QueryDone { .. })
            ),
            "{line}: {}",
            failure(&run(&worker, &line, true))
        );
    }

    let events = read_folder(&worker, &keys);

    assert_eq!(columns_of(&events), ["key", "name", "city"]);
    assert_eq!(
        page_cells(&events, 0),
        keys,
        "the key that is no hash keeps its row"
    );
    assert_eq!(
        page_cells(&events, 1),
        ["Klant 1", "<nil>", "Klant 2"],
        "and only its own fields stay empty"
    );
    assert_eq!(
        page_cells(&events, 2),
        ["Antwerpen", "<nil>", "Gent"],
        "the hashes beside it are read whole"
    );
    assert!(
        matches!(events.last(), Some(Event::QueryDone { .. })),
        "the folder still answered: {}",
        failure(&events)
    );

    clear(
        &worker,
        &keys.iter().map(String::as_str).collect::<Vec<_>>(),
    );
}

// The cancel flag is read between the pipelines of a folder table: a read the user stopped says it
// was cancelled and stops asking the server for hashes, instead of shipping a part of the folder as
// if it were all of it.
#[test]
#[ignore]
fn a_cancelled_folder_read_reports_cancelled_and_stops_reading() {
    const FOLDER: usize = 450;
    let prefix = "osprey-test:folder-table:cancelled:";
    let worker = connected(|_| {});
    seed_hashes(&worker, prefix, FOLDER);
    let keys: Vec<String> = (0..FOLDER).map(|n| format!("{prefix}{n}")).collect();
    let scans = calls("hscan");

    // The read clears the flag when it starts, so the flag goes up again the moment it can: the read
    // has to see it before one of its batches, and stop there.
    let answered = Arc::new(AtomicBool::new(false));
    let raising = {
        let cancel = Arc::clone(&worker.cancel);
        let answered = Arc::clone(&answered);
        std::thread::spawn(move || {
            while !answered.load(Ordering::Relaxed) {
                cancel.store(true, Ordering::Relaxed);
                std::hint::spin_loop();
            }
        })
    };
    let events = read_folder(&worker, &keys);
    answered.store(true, Ordering::Relaxed);
    raising.join().unwrap();
    let asked = calls("hscan") - scans;
    unseed_hashes(&worker, prefix, FOLDER);

    assert_eq!(failure(&events), "cancelled");
    assert!(
        asked < FOLDER_KEYS as u64,
        "{asked} hashes were read after the cancel"
    );
}

// A folder table reopens a lost connection like a run, a key read or a scan: one outside the
// commands that reopen left the dead socket in its slot, so every later command on that connection
// failed, and one that never reopened stayed failed for a folder the user still sees in the tree.
#[test]
#[ignore]
fn a_folder_read_on_a_dropped_connection_marks_it_lost_and_the_next_one_reopens_it() {
    let keys = [
        "osprey-test:folder-table:dropped:1".to_owned(),
        "osprey-test:folder-table:dropped:2".to_owned(),
    ];
    let mut proxy = KillableProxy::start();
    let worker = through(&proxy);
    for key in &keys {
        assert!(
            matches!(
                run(&worker, &format!("HSET {key} name \"Klant 1\""), true).last(),
                Some(Event::QueryDone { .. })
            ),
            "{key} did not go in"
        );
    }

    proxy.kill();
    let failed = read_folder(&worker, &keys);
    assert!(
        failure(&failed).ends_with(LOST),
        "the folder read does not find the connection lost: {failed:?}"
    );

    proxy.revive();
    let events = read_folder(&worker, &keys);
    assert!(
        matches!(
            events.as_slice(),
            [
                Event::Connected { .. },
                Event::ContextChanged(_),
                ..,
                Event::QueryDone { .. }
            ]
        ),
        "the folder read after the network came back did not reopen the connection: {events:?}"
    );

    clear(
        &worker,
        &keys.iter().map(String::as_str).collect::<Vec<_>>(),
    );
}
