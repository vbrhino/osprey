//! The Redis thread: connecting, enforcing read-only, running one command per non-empty line of a
//! script, shaping every reply into a result set, stopping a query the UI cancels, and scanning the
//! keys of the key tree.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, Sender};
use std::time::{Duration, Instant};

use redis::{ErrorKind, RedisError, Value};

use crate::conn::config::DbKey;
use crate::db::catalog::Item;
use crate::db::protocol::Event;
use crate::kv::command::parse_line;
use crate::kv::health;
use crate::kv::protocol::{KvCommand, KvConfig};
use crate::kv::readonly::check_read_only;
use crate::kv::reply::shape;

/// How long one connect attempt may take before the UI is told it failed.
const CONNECT_TIMEOUT: Duration = Duration::from_secs(10);
/// How long the connection waits for the server to answer one command.
const READ_TIMEOUT: Duration = Duration::from_secs(30);
/// What the UI is told about a query it cancelled itself.
const CANCELLED: &str = "cancelled";
/// What the UI is told about a command with no connection to run on.
const NOT_CONNECTED: &str = "not connected";
/// What the status bar shows for a server that will not name its version.
const UNVERSIONED: &str = "Redis";
/// Keys one scan collects before it stops, wherever the cursor stands then.
const SCAN_LIMIT: usize = 10_000;
/// How many keys one `SCAN` round is asked to look at.
const SCAN_COUNT: usize = 1_000;

/// The channels to the Redis thread; dropping `commands` ends it, dropping `events` at its next event.
pub struct KvHandle {
    /// Send requests to the Redis thread here.
    pub commands: Sender<KvCommand>,
    /// Read what happened on the Redis thread from here.
    pub events: Receiver<Event>,
    /// Set by the UI to ask the Redis thread to cancel the query it is running.
    pub cancel: Arc<AtomicBool>,
}

/// Starts the Redis thread. `notify` is called after every event sent (UI passes ctx.request_repaint).
pub fn spawn(notify: impl Fn() + Send + 'static) -> KvHandle {
    let (commands, cmd_rx) = std::sync::mpsc::channel();
    let (evt_tx, events) = std::sync::mpsc::channel();
    let cancel = Arc::new(AtomicBool::new(false));
    let handle_cancel = Arc::clone(&cancel);
    std::thread::spawn(move || run(cmd_rx, evt_tx, cancel, notify));
    KvHandle {
        commands,
        events,
        cancel: handle_cancel,
    }
}

/// Owns the connection until the UI goes away, handling one command at a time.
fn run(
    cmd_rx: Receiver<KvCommand>,
    evt_tx: Sender<Event>,
    cancel: Arc<AtomicBool>,
    notify: impl Fn() + Send + 'static,
) {
    let mut connection = None;
    while let Ok(cmd) = cmd_rx.recv() {
        let uplink = Uplink {
            events: &evt_tx,
            notify: &notify,
            cancel: &cancel,
        };
        if !handle(cmd, &mut connection, uplink) {
            break;
        }
    }
}

/// The way back to the UI, and the flag it raises to stop the query the Redis thread is running.
#[derive(Clone, Copy)]
struct Uplink<'a> {
    events: &'a Sender<Event>,
    notify: &'a dyn Fn(),
    cancel: &'a AtomicBool,
}

impl Uplink<'_> {
    /// Sends one event, then wakes the UI; false when the UI dropped its receiver.
    fn send(&self, event: Event) -> bool {
        if self.events.send(event).is_err() {
            return false;
        }
        (self.notify)();
        true
    }
}

/// An open connection and what belongs to it: the settings it was opened with, kept to answer the
/// context of a query without the UI, and the database index its session is in now — `SELECT` moves
/// it. Its password never leaves this struct and is never formatted.
struct Connection {
    con: redis::Connection,
    config: KvConfig,
    /// The database index the session runs in.
    db: i64,
    /// The index the UI was last told about: a query that moved nothing reports nothing.
    reported: i64,
}

/// Handles one command; false means the UI dropped its receiver and the thread should end.
fn handle(cmd: KvCommand, connection: &mut Option<Connection>, uplink: Uplink<'_>) -> bool {
    match cmd {
        // A connect replaces the connection it follows, so a failed one leaves nothing behind that
        // the UI, which was told it failed, could still run a command on.
        KvCommand::Connect(cfg) => {
            *connection = None;
            let db = cfg.db;
            let (con, server) = match connect(&cfg) {
                Ok(opened) => opened,
                Err(message) => return uplink.send(Event::ConnectFailed { message }),
            };
            if !uplink.send(Event::Connected { server }) {
                return false;
            }
            let key = context_of(&cfg, db);
            *connection = Some(Connection {
                con,
                config: cfg,
                db,
                reported: db,
            });
            uplink.send(Event::ContextChanged(key))
        }
        KvCommand::Execute {
            query_id,
            script,
            allow_write,
        } => {
            // A flag set for a query that already ended, or for none at all, may not eat this one.
            uplink.cancel.store(false, Ordering::Relaxed);
            match connection.as_mut() {
                None => uplink.send(Event::QueryFailed {
                    query_id,
                    message: NOT_CONNECTED.to_owned(),
                }),
                // The single-use override: for this command alone the gate is not asked, whatever
                // the connection itself allows.
                Some(open) => execute(open, query_id, &script, allow_write, uplink),
            }
        }
        KvCommand::Scan { request_id, prefix } => {
            // A scan is cancellable too, and a flag left over from the query before it may not stop
            // this one before its first round goes out.
            uplink.cancel.store(false, Ordering::Relaxed);
            let answer = match connection.as_mut() {
                None => Err(NOT_CONNECTED.to_owned()),
                Some(open) => scan(open, &prefix, uplink),
            };
            uplink.send(match answer {
                Ok((keys, complete)) => Event::KeysScanned {
                    request_id,
                    prefix,
                    keys,
                    complete,
                },
                Err(message) => Event::ScanFailed {
                    request_id,
                    prefix,
                    message,
                },
            })
        }
        // A fixed read of `INFO` that does not pass the read-only gate, like a catalog query.
        KvCommand::Health => uplink.send(match connection.as_mut() {
            None => Event::HealthFailed(NOT_CONNECTED.to_owned()),
            Some(open) => match health::read(&mut open.con) {
                Ok(health) => Event::Health(health),
                Err(error) => Event::HealthFailed(error_text(&error)),
            },
        }),
        KvCommand::Disconnect => {
            *connection = None;
            uplink.send(Event::Disconnected)
        }
        KvCommand::Shutdown => false,
    }
}

/// Opens a connection with these settings and reads the server's version from it; the message of a
/// failure is what the UI shows the user.
fn connect(cfg: &KvConfig) -> Result<(redis::Connection, String), String> {
    let client = redis::Client::open(cfg.url()).map_err(|error| error_text(&error))?;
    let mut con = client
        .get_connection_with_timeout(CONNECT_TIMEOUT)
        .map_err(|error| error_text(&error))?;
    // The handshake timeout is over; from here a command that never gets an answer is what this
    // budget says goodbye to, rather than a thread the UI waits on forever.
    con.set_read_timeout(Some(READ_TIMEOUT))
        .map_err(|error| error_text(&error))?;
    let server = server_version(&mut con)?;
    Ok((con, server))
}

/// `Redis <version>` from `INFO server`. This is the first command the connection sends, and the
/// only one that can tell a refused login from a usable connection: with `NOAUTH` or `WRONGPASS`
/// nothing this connection sends will work, so the server's words end the connect attempt.
/// `INFO` itself sits in the ACL categories `@slow` and `@dangerous`, so an account that may read
/// every key is refused it — that is no reason to refuse the connection, and a server that says
/// nothing about its version is still a connection: the version only fills the status bar.
fn server_version(con: &mut redis::Connection) -> Result<String, String> {
    match redis::cmd("INFO").arg("server").query::<String>(con) {
        Ok(info) => Ok(match redis_version(&info) {
            Some(version) => format!("Redis {version}"),
            None => UNVERSIONED.to_owned(),
        }),
        Err(error) if refused_login(&error) => Err(error_text(&error)),
        Err(_) => Ok(UNVERSIONED.to_owned()),
    }
}

/// True when the server refused the login itself, rather than one command this account may not run.
fn refused_login(error: &RedisError) -> bool {
    error.kind() == ErrorKind::AuthenticationFailed
        || matches!(error.code(), Some("NOAUTH") | Some("WRONGPASS"))
}

/// The version on the `redis_version:` line of an `INFO server` reply.
fn redis_version(info: &str) -> Option<&str> {
    info.lines()
        .find_map(|line| line.trim().strip_prefix("redis_version:"))
        .map(str::trim)
        .filter(|version| !version.is_empty())
}

/// Runs every non-empty line of one script as one command, each reply shaped into its own result
/// set, and reports how the query ended; false means the UI dropped its receiver. A line the parser
/// refuses, a line the gate refuses, or a reply the server answers with an error ends the query:
/// Redis has no rollback, so what came before it stands and what comes after it never goes out.
fn execute(
    open: &mut Connection,
    query_id: u64,
    script: &str,
    allow_write: bool,
    uplink: Uplink<'_>,
) -> bool {
    let started = Instant::now();
    let guarded = open.config.read_only && !allow_write;
    let mut set_index = 0;
    let mut total_rows = 0;
    let mut failed: Option<String> = None;

    for line in script.lines() {
        if uplink.cancel.load(Ordering::Relaxed) {
            failed = Some(CANCELLED.to_owned());
            break;
        }
        let args = match parse_line(line) {
            Ok(args) if args.is_empty() => continue,
            Ok(args) => args,
            Err(message) => {
                failed = Some(message);
                break;
            }
        };
        // Refused before a single byte of the command goes out: Redis has no backstop behind the gate.
        if guarded && let Err(refused) = check_read_only(&args) {
            failed = Some(refused.to_string());
            break;
        }

        let mut command = redis::cmd(args[0].as_str());
        for arg in &args[1..] {
            command.arg(arg);
        }
        let reply = match command.query::<Value>(&mut open.con) {
            Ok(reply) => reply,
            Err(error) => {
                failed = Some(error_text(&error));
                break;
            }
        };

        let set = shape(&args, &reply);
        total_rows += set.row_count() as u64;
        if !uplink.send(Event::ResultStarted {
            query_id,
            set_index,
            columns: set.columns().to_vec(),
        }) {
            return false;
        }
        if !uplink.send(Event::Rows {
            query_id,
            set_index,
            rows: set,
        }) {
            return false;
        }
        set_index += 1;

        // The server moved the session; the context event at the end of the query is what tells the
        // UI which database its next command runs in.
        if args[0].eq_ignore_ascii_case("SELECT")
            && let Some(db) = args.get(1).and_then(|arg| arg.parse::<i64>().ok())
        {
            open.db = db;
        }
    }

    // A query that failed part way can still have moved the session: the database the UI shows, and
    // files its next query under, has to follow the connection, not the line the query ended on.
    let reported = if let Some(message) = failed {
        uplink.send(Event::QueryFailed { query_id, message })
    } else {
        uplink.send(Event::QueryDone {
            query_id,
            elapsed: started.elapsed(),
            total_rows,
        })
    };
    reported && report_context(open, uplink)
}

/// The keys under `prefix`, each with its type: `SCAN` rounds until the cursor comes back to 0 or
/// [`SCAN_LIMIT`] keys are in hand, then one pipelined `TYPE` per key. The flag says whether the
/// cursor ran out on its own; a scan that stopped at the limit has keys left to find.
fn scan(
    open: &mut Connection,
    prefix: &str,
    uplink: Uplink<'_>,
) -> Result<(Vec<Item>, bool), String> {
    let pattern = format!("{}*", glob_escape(prefix));
    let mut keys: Vec<String> = Vec::new();
    let mut cursor = 0;
    let complete = loop {
        if uplink.cancel.load(Ordering::Relaxed) {
            return Err(CANCELLED.to_owned());
        }
        let (next, found): (u64, Vec<String>) = redis::cmd("SCAN")
            .arg(cursor)
            .arg("MATCH")
            .arg(&pattern)
            .arg("COUNT")
            .arg(SCAN_COUNT)
            .query(&mut open.con)
            .map_err(|error| error_text(&error))?;
        keys.extend(found);
        cursor = next;
        if cursor == 0 {
            break true;
        }
        if keys.len() >= SCAN_LIMIT {
            break false;
        }
    };

    // `SCAN` may hand the same key twice while the server rehashes, and every key would take a
    // `TYPE` and a row of its own in the tree.
    keys.sort();
    keys.dedup();

    let kinds: Vec<String> = if keys.is_empty() {
        Vec::new()
    } else {
        let mut pipeline = redis::pipe();
        for key in &keys {
            pipeline.cmd("TYPE").arg(key);
        }
        pipeline
            .query(&mut open.con)
            .map_err(|error| error_text(&error))?
    };

    Ok((
        keys.into_iter()
            .zip(kinds)
            .map(|(name, detail)| Item { name, detail })
            .collect(),
        complete,
    ))
}

/// The glob characters of a `MATCH` pattern behind a backslash, so a folder of the key tree is
/// matched as written: a folder named `user*:` must not list every folder starting with `user`.
fn glob_escape(prefix: &str) -> String {
    let mut out = String::with_capacity(prefix.len());
    for ch in prefix.chars() {
        if matches!(ch, '*' | '?' | '[' | ']' | '\\') {
            out.push('\\');
        }
        out.push(ch);
    }
    out
}

/// The server and database this connection runs in, as the app names them.
fn context_of(config: &KvConfig, db: i64) -> DbKey {
    DbKey {
        server_name: format!("redis://{}:{}", config.host, config.port),
        database: db.to_string(),
    }
}

/// Tells the UI which database the connection runs in when a command moved it; false means the UI
/// dropped its receiver.
fn report_context(open: &mut Connection, uplink: Uplink<'_>) -> bool {
    if open.db == open.reported {
        return true;
    }
    open.reported = open.db;
    uplink.send(Event::ContextChanged(context_of(&open.config, open.db)))
}

/// The words of a Redis error the user can act on: the server's own code and text for a command it
/// refused, and for a failure of the client itself the message it carries.
fn error_text(error: &RedisError) -> String {
    match (error.code(), error.detail()) {
        (Some(code), Some(detail)) => format!("{code} {detail}"),
        (Some(code), None) => code.to_owned(),
        (None, _) => error.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::AtomicUsize;
    use std::sync::mpsc::RecvTimeoutError;

    /// How long the Redis thread may take to answer a command that needs no server.
    const ANSWER_WITHIN: Duration = Duration::from_secs(5);

    fn config_to(port: u16) -> KvConfig {
        KvConfig {
            host: "127.0.0.1".to_owned(),
            port,
            ..KvConfig::default()
        }
    }

    // A refused TCP connection has to reach the UI as a worded ConnectFailed, not be swallowed.
    #[test]
    fn connect_to_a_closed_port_reports_connect_failed() {
        let worker = spawn(|| {});
        worker
            .commands
            .send(KvCommand::Connect(config_to(1)))
            .unwrap();

        let event = worker.events.recv_timeout(ANSWER_WITHIN).unwrap();
        assert!(
            matches!(event, Event::ConnectFailed { message } if !message.is_empty()),
            "the UI shows this message to the user"
        );
    }

    // The UI drops events of any other query_id, so Execute answers under the id it was given.
    #[test]
    fn execute_without_a_connection_answers_its_own_query() {
        let worker = spawn(|| {});
        worker
            .commands
            .send(KvCommand::Execute {
                query_id: 7,
                script: "GET user:1".to_owned(),
                allow_write: false,
            })
            .unwrap();

        let event = worker.events.recv_timeout(ANSWER_WITHIN).unwrap();
        assert!(
            matches!(event, Event::QueryFailed { query_id: 7, message } if message == NOT_CONNECTED)
        );
    }

    // The key tree matches the answer to the folder it opened: without a connection there is nothing
    // to list, and the folder it asked for still has to come back in the event.
    #[test]
    fn scan_without_a_connection_names_the_folder_it_could_not_list() {
        let worker = spawn(|| {});
        worker
            .commands
            .send(KvCommand::Scan {
                request_id: 4,
                prefix: "mssql-ui:".to_owned(),
            })
            .unwrap();

        let event = worker.events.recv_timeout(ANSWER_WITHIN).unwrap();
        assert!(
            matches!(event, Event::ScanFailed { request_id: 4, prefix, message }
                if prefix == "mssql-ui:" && message == NOT_CONNECTED)
        );
    }

    // The UI waits for Health or HealthFailed; a health request without a connection must answer
    // instead of staying silent.
    #[test]
    fn health_without_a_connection_fails_with_not_connected() {
        let worker = spawn(|| {});
        worker.commands.send(KvCommand::Health).unwrap();

        let event = worker.events.recv_timeout(ANSWER_WITHIN).unwrap();
        assert!(matches!(event, Event::HealthFailed(message) if message == NOT_CONNECTED));
    }

    // A cancel flag the UI set too early, or for a query that ended without looking at it, would
    // otherwise stop the next query before its first command goes out.
    #[test]
    fn execute_clears_the_cancel_flag_before_it_starts() {
        let worker = spawn(|| {});
        worker.cancel.store(true, Ordering::Relaxed);
        worker
            .commands
            .send(KvCommand::Execute {
                query_id: 1,
                script: "GET user:1".to_owned(),
                allow_write: false,
            })
            .unwrap();

        assert!(matches!(
            worker.events.recv_timeout(ANSWER_WITHIN).unwrap(),
            Event::QueryFailed { query_id: 1, .. }
        ));
        assert!(!worker.cancel.load(Ordering::Relaxed));
    }

    // notify fires once per event: zero leaves the window unpainted, twice repaints it every frame.
    // And a command answered in the middle of the queue must not end the thread: the Disconnect
    // behind it would never be answered.
    #[test]
    fn notify_fires_once_per_event() {
        let notified = Arc::new(AtomicUsize::new(0));
        let counter = Arc::clone(&notified);
        let worker = spawn(move || {
            counter.fetch_add(1, Ordering::Relaxed);
        });

        for cmd in [
            KvCommand::Execute {
                query_id: 1,
                script: String::new(),
                allow_write: false,
            },
            KvCommand::Scan {
                request_id: 2,
                prefix: String::new(),
            },
            KvCommand::Disconnect,
        ] {
            worker.commands.send(cmd).unwrap();
        }
        worker.commands.send(KvCommand::Shutdown).unwrap();
        drop(worker.commands);

        let mut events = Vec::new();
        while let Ok(event) = worker.events.recv() {
            events.push(event);
        }
        assert_eq!(events.len(), 3);
        assert!(matches!(events[0], Event::QueryFailed { query_id: 1, .. }));
        assert!(matches!(events[1], Event::ScanFailed { request_id: 2, .. }));
        assert!(matches!(events[2], Event::Disconnected));
        assert_eq!(notified.load(Ordering::Relaxed), 3);
    }

    // Shutdown has to leave the loop, or the thread and its connection outlive the window.
    #[test]
    fn shutdown_ends_the_thread() {
        let worker = spawn(|| {});
        worker.commands.send(KvCommand::Shutdown).unwrap();

        assert!(matches!(
            worker.events.recv_timeout(ANSWER_WITHIN),
            Err(RecvTimeoutError::Disconnected)
        ));
    }

    // A window that closes without Shutdown drops the sender; recv() fails and the thread must notice.
    #[test]
    fn dropping_the_commands_sender_ends_the_thread() {
        let worker = spawn(|| {});
        drop(worker.commands);

        assert!(matches!(
            worker.events.recv_timeout(ANSWER_WITHIN),
            Err(RecvTimeoutError::Disconnected)
        ));
    }
}
