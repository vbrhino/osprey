//! The Redis thread: connecting, enforcing read-only, running one command per non-empty line of a
//! script, shaping every reply into a result set, stopping a query the UI cancels, and scanning the
//! keys of the key tree.

use std::collections::HashSet;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, Sender};
use std::time::{Duration, Instant};

use redis::{ConnectionLike, ErrorKind, RedisError, Value};

use crate::conn::config::{ConnConfig, DbKey};
use crate::engine::event::Event;
use crate::engine::event::Item;
use crate::engine::{Handle, Uplink};
use crate::kv::command::{escape_bytes, is_comment, parse_line, unescape, words};
use crate::kv::health;
use crate::kv::memory::{self, KeyUsage};
use crate::kv::protocol::{KeyCursor, KeyHeader, KvCommand, KvConfig, StreamConsumer};
use crate::kv::readonly::check_read_only;
use crate::kv::reply::{
    consumers_command, count_of, folder_batches, folder_read_command, folder_table, groups_command,
    header_commands, key_header, length_command, next_page, page_command, page_entries, shape,
    stream_consumers, string_read, timeline,
};
use crate::model::result::ResultSet;

/// How long one connect attempt may take before the UI is told it failed.
const CONNECT_TIMEOUT: Duration = Duration::from_secs(10);
/// How long the connection waits for the server to answer one command.
const READ_TIMEOUT: Duration = Duration::from_secs(30);
/// What the UI is told about a query it cancelled itself.
const CANCELLED: &str = "cancelled";
/// What the UI is told about a command with no connection to run on.
const NOT_CONNECTED: &str = "not connected";
/// What a failed command adds when its connection did not survive the failure.
const LOST: &str = "the connection was lost, reconnecting on the next run";
/// What a command says when the lost connection it needed could not reopen, ahead of the reason.
const RECONNECT_FAILED: &str = "reconnecting failed";
/// What a health poll says while the connection waits to be reopened by the next run.
const HEALTH_LOST: &str = "the connection was lost";
/// What the status bar shows for a server that will not name its version.
const UNVERSIONED: &str = "Redis";
/// Keys one scan collects before it stops, wherever the cursor stands then.
const SCAN_LIMIT: usize = 10_000;
/// How many keys one `SCAN` round is asked to look at.
const SCAN_COUNT: usize = 1_000;
/// Keys one analysis pipeline asks `TYPE`, `MEMORY USAGE` and `TTL` of.
const ANALYSE_CHUNK: usize = 100;
/// The pause between two analysis pipelines, so a busy server is not flooded.
const ANALYSE_PAUSE: Duration = Duration::from_millis(2);

/// The channels to the engine thread; see [`Handle`].
pub type KvHandle = Handle<KvCommand>;

/// Starts the Redis thread. `notify` is called after every event sent (UI passes ctx.request_repaint).
pub fn spawn(notify: impl Fn() + Send + 'static) -> KvHandle {
    let (commands, cmd_rx) = std::sync::mpsc::channel();
    let (evt_tx, events) = std::sync::mpsc::channel();
    let cancel = Arc::new(AtomicBool::new(false));
    let handle_cancel = Arc::clone(&cancel);
    std::thread::spawn(move || run(cmd_rx, evt_tx, cancel, notify));
    Handle {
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
    let mut slot = Slot::Closed;
    while let Ok(cmd) = cmd_rx.recv() {
        let uplink = Uplink {
            events: &evt_tx,
            notify: &notify,
            cancel: &cancel,
        };
        if !handle(cmd, &mut slot, uplink) {
            break;
        }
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

/// What the Redis thread holds between two commands.
enum Slot {
    /// No connection: none was opened, the UI closed it, or it could not reopen.
    Closed,
    /// A connection commands run on.
    Open(Connection),
    /// A connection whose socket broke or fell out of step with the server: its settings and the
    /// database index it was in, which the next command that needs the server reopens it with.
    Lost { config: KvConfig, db: i64 },
}

impl Slot {
    /// The open connection, if there is one.
    fn open(&mut self) -> Option<&mut Connection> {
        match self {
            Slot::Open(connection) => Some(connection),
            Slot::Closed | Slot::Lost { .. } => None,
        }
    }

    /// Marks the open connection lost, keeping what reopening it takes; its socket is dropped.
    fn lose(&mut self) {
        if let Slot::Open(connection) = std::mem::replace(self, Slot::Closed) {
            *self = Slot::Lost {
                config: connection.config,
                db: connection.db,
            };
        }
    }
}

/// A command that failed: the words the UI shows, and whether its connection went with it.
struct Failure {
    message: String,
    lost: bool,
}

impl Failure {
    /// How `error`, which a command on `con` failed with, is reported. A broken socket, an answer
    /// the client could not read, and an answer that never came all leave the connection out of
    /// step with the server: the next command would read the reply meant for this one.
    fn of(con: &redis::Connection, error: &RedisError) -> Self {
        let lost = !con.is_open() || error.is_unrecoverable_error() || error.is_timeout();
        let text = error_text(error);
        Failure {
            message: if lost {
                format!("{text}; {LOST}")
            } else {
                text
            },
            lost,
        }
    }

    /// A failure that leaves the connection as it was.
    fn kept(message: String) -> Self {
        Failure {
            message,
            lost: false,
        }
    }
}

/// How a command finds its connection after a reopen of a lost one was tried.
enum Revived {
    /// The slot holds an open connection, or none that the command could reopen.
    Ready,
    /// Reopening failed for this reason; the slot is closed.
    Failed(String),
    /// The UI went away; the Redis thread ends.
    Gone,
}

/// Whether `cmd` reopens a lost connection before it runs. A health poll is not the user asking for
/// the server: it may not reopen a connection the user is not using, nor close it while the network
/// is still down.
fn reopens(cmd: &KvCommand) -> bool {
    matches!(
        cmd,
        KvCommand::Execute { .. }
            | KvCommand::ReadKey { .. }
            | KvCommand::FolderTable { .. }
            | KvCommand::KeyConsumers { .. }
            | KvCommand::Scan { .. }
            | KvCommand::Analyse { .. }
    )
}

/// The event `cmd` fails with, carrying `message`; `None` for a command that does not reopen a lost
/// connection.
fn failure_of(cmd: &KvCommand, message: String) -> Option<Event> {
    match cmd {
        KvCommand::Execute { query_id, .. } => Some(Event::QueryFailed {
            query_id: *query_id,
            message,
        }),
        KvCommand::Analyse { query_id, .. } => Some(Event::QueryFailed {
            query_id: *query_id,
            message,
        }),
        KvCommand::ReadKey { query_id, .. } => Some(Event::QueryFailed {
            query_id: *query_id,
            message,
        }),
        KvCommand::FolderTable { query_id, .. } => Some(Event::QueryFailed {
            query_id: *query_id,
            message,
        }),
        KvCommand::Scan { request_id, prefix } => Some(Event::ScanFailed {
            request_id: *request_id,
            prefix: prefix.clone(),
            message,
        }),
        KvCommand::KeyConsumers {
            request_id, group, ..
        } => Some(Event::KeyConsumersFailed {
            request_id: *request_id,
            group: group.clone(),
            message,
        }),
        KvCommand::Connect(_) | KvCommand::Health | KvCommand::Disconnect | KvCommand::Shutdown => {
            None
        }
    }
}

/// Reopens a lost connection once, with the settings it was opened with, back in the database index
/// it was in. The UI is told `Connected`, which reloads its key tree, then the database it is in.
/// A reopen that fails leaves the slot closed and its reason with the caller.
fn revive(slot: &mut Slot, uplink: Uplink<'_>) -> Revived {
    let lost = std::mem::replace(slot, Slot::Closed);
    let Slot::Lost { config, db } = lost else {
        *slot = lost;
        return Revived::Ready;
    };
    let (mut con, server) = match connect(&config) {
        Ok(opened) => opened,
        Err(reason) => return Revived::Failed(reason),
    };
    // The connect lands in the profile's database; a `SELECT` since moved the session elsewhere. An
    // index the server no longer takes leaves it where it landed, and the UI is told that one.
    let landed = if db != config.db && redis::cmd("SELECT").arg(db).query::<()>(&mut con).is_ok() {
        db
    } else {
        config.db
    };
    if !uplink.send(Event::Connected { server }) {
        return Revived::Gone;
    }
    let key = context_of(&config, landed);
    *slot = Slot::Open(Connection {
        con,
        config,
        db: landed,
        reported: landed,
    });
    // Told even when nothing moved: `Connected` makes the UI forget the database it was in.
    if uplink.send(Event::ContextChanged(key)) {
        Revived::Ready
    } else {
        Revived::Gone
    }
}

/// Handles one command; false means the UI dropped its receiver and the thread should end.
fn handle(cmd: KvCommand, slot: &mut Slot, uplink: Uplink<'_>) -> bool {
    if reopens(&cmd) {
        match revive(slot, uplink) {
            Revived::Ready => {}
            Revived::Gone => return false,
            Revived::Failed(reason) => {
                let message = format!("{RECONNECT_FAILED}: {reason}");
                return failure_of(&cmd, message).is_none_or(|failed| uplink.send(failed))
                    && uplink.send(Event::Disconnected);
            }
        }
    }
    match cmd {
        // A connect replaces the connection it follows, so a failed one leaves nothing behind that
        // the UI, which was told it failed, could still run a command on.
        KvCommand::Connect(cfg) => {
            *slot = Slot::Closed;
            let db = cfg.db;
            let (con, server) = match connect(&cfg) {
                Ok(opened) => opened,
                Err(message) => return uplink.send(Event::ConnectFailed { message }),
            };
            if !uplink.send(Event::Connected { server }) {
                return false;
            }
            let key = context_of(&cfg, db);
            *slot = Slot::Open(Connection {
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
            let ended = match slot.open() {
                None => {
                    return uplink.send(Event::QueryFailed {
                        query_id,
                        message: NOT_CONNECTED.to_owned(),
                    });
                }
                // The single-use override: for this command alone the gate is not asked, whatever
                // the connection itself allows.
                Some(open) => execute(open, query_id, &script, allow_write, uplink),
            };
            match ended {
                Ended::Reported => true,
                Ended::Lost => {
                    slot.lose();
                    true
                }
                Ended::Gone => false,
            }
        }
        KvCommand::ReadKey {
            query_id,
            key,
            kind,
            from,
            filter,
        } => {
            // A cancel flag left over from the query before it may not stop this one before its
            // first command goes out.
            uplink.cancel.store(false, Ordering::Relaxed);
            let ended = match slot.open() {
                None => {
                    return uplink.send(Event::QueryFailed {
                        query_id,
                        message: NOT_CONNECTED.to_owned(),
                    });
                }
                Some(open) => read_key(open, query_id, &key, &kind, from, &filter, uplink),
            };
            match ended {
                Ended::Reported => true,
                Ended::Lost => {
                    slot.lose();
                    true
                }
                Ended::Gone => false,
            }
        }
        KvCommand::FolderTable { query_id, keys } => {
            // As for a page of one key: a cancel flag left over from the query before it may not
            // stop this one before its first pipeline goes out.
            uplink.cancel.store(false, Ordering::Relaxed);
            let ended = match slot.open() {
                None => {
                    return uplink.send(Event::QueryFailed {
                        query_id,
                        message: NOT_CONNECTED.to_owned(),
                    });
                }
                Some(open) => read_folder(open, query_id, &keys, uplink),
            };
            match ended {
                Ended::Reported => true,
                Ended::Lost => {
                    slot.lose();
                    true
                }
                Ended::Gone => false,
            }
        }
        KvCommand::Scan { request_id, prefix } => {
            uplink.cancel.store(false, Ordering::Relaxed);
            // A scan is cancellable too, and a flag left over from the query before it may not stop
            // this one before its first round goes out.
            let answer = match slot.open() {
                None => Err(Failure::kept(NOT_CONNECTED.to_owned())),
                Some(open) => scan(open, &prefix, uplink),
            };
            uplink.send(match answer {
                Ok((keys, complete)) => Event::KeysScanned {
                    request_id,
                    prefix,
                    keys,
                    complete,
                },
                Err(failure) => {
                    if failure.lost {
                        slot.lose();
                    }
                    Event::ScanFailed {
                        request_id,
                        prefix,
                        message: failure.message,
                    }
                }
            })
        }
        // Who reads one group of a stream: a read the app built itself, like the header of the key,
        // answered to the tab that asked for it and never a query of its own.
        KvCommand::KeyConsumers {
            request_id,
            key,
            group,
        } => {
            let answer = match slot.open() {
                None => Err(Failure::kept(NOT_CONNECTED.to_owned())),
                Some(open) => consumers(open, &key, &group),
            };
            uplink.send(match answer {
                Ok(consumers) => Event::KeyConsumers {
                    request_id,
                    group,
                    consumers,
                },
                Err(failure) => {
                    if failure.lost {
                        slot.lose();
                    }
                    Event::KeyConsumersFailed {
                        request_id,
                        group,
                        message: failure.message,
                    }
                }
            })
        }
        KvCommand::Analyse { query_id, sample } => {
            uplink.cancel.store(false, Ordering::Relaxed);
            let started = Instant::now();
            let sets = match slot.open() {
                None => Err(Failure::kept(NOT_CONNECTED.to_owned())),
                Some(open) => analyse(open, sample, uplink),
            };
            match sets {
                Ok(sets) => report_sets(query_id, sets, started, uplink),
                Err(failure) => {
                    if failure.lost {
                        slot.lose();
                    }
                    uplink.send(Event::QueryFailed {
                        query_id,
                        message: failure.message,
                    })
                }
            }
        }
        // A fixed read of `INFO` that does not pass the read-only gate, like a catalog query.
        KvCommand::Health => {
            let answer = match slot {
                Slot::Closed => Event::HealthFailed(NOT_CONNECTED.to_owned()),
                Slot::Lost { .. } => Event::HealthFailed(HEALTH_LOST.to_owned()),
                Slot::Open(open) => match health::read(&mut open.con) {
                    Ok(health) => Event::Health(health),
                    Err(error) => {
                        let failure = Failure::of(&open.con, &error);
                        if failure.lost {
                            slot.lose();
                        }
                        Event::HealthFailed(failure.message)
                    }
                },
            };
            uplink.send(answer)
        }
        KvCommand::Disconnect => {
            *slot = Slot::Closed;
            uplink.send(Event::Disconnected)
        }
        KvCommand::Shutdown => false,
    }
}

/// Opens one short-lived connection with these settings, pings it and returns the server's version;
/// it runs nothing else and closes the connection again.
pub(crate) fn test_connect(cfg: &ConnConfig) -> Result<String, String> {
    test_connect_within(&KvConfig::from_conn(cfg)?, CONNECT_TIMEOUT, READ_TIMEOUT)
}

/// [`test_connect`] with the two time budgets given.
fn test_connect_within(
    config: &KvConfig,
    connect_timeout: Duration,
    read_timeout: Duration,
) -> Result<String, String> {
    let (mut con, server) = connect_within(config, connect_timeout, read_timeout)?;
    redis::cmd("PING")
        .query::<String>(&mut con)
        .map_err(|error| connect_text(config, read_timeout, &error))?;
    Ok(server)
}

/// Opens a connection with these settings and reads the server's version from it; the message of a
/// failure is what the UI shows the user.
fn connect(cfg: &KvConfig) -> Result<(redis::Connection, String), String> {
    connect_within(cfg, CONNECT_TIMEOUT, READ_TIMEOUT)
}

/// [`connect`] with the two time budgets given.
fn connect_within(
    cfg: &KvConfig,
    connect_timeout: Duration,
    read_timeout: Duration,
) -> Result<(redis::Connection, String), String> {
    let client = redis::Client::open(cfg.url()).map_err(|error| error_text(&error))?;
    let mut con = client
        .get_connection_with_timeout(connect_timeout)
        .map_err(|error| connect_text(cfg, connect_timeout, &error))?;
    // The handshake timeout is over; from here a command that never gets an answer is what this
    // budget says goodbye to, rather than a thread the UI waits on forever.
    con.set_read_timeout(Some(read_timeout))
        .map_err(|error| error_text(&error))?;
    let server = server_version(&mut con, cfg, read_timeout)?;
    Ok((con, server))
}

/// `Redis <version>` from `INFO server`. This is the first command the connection sends, and the
/// only one that can tell a refused login from a usable connection: with `NOAUTH` or `WRONGPASS`
/// nothing this connection sends will work, so the server's words end the connect attempt.
/// `INFO` itself sits in the ACL categories `@slow` and `@dangerous`, so an account that may read
/// every key is refused it — that is no reason to refuse the connection, and a server that says
/// nothing about its version is still a connection: the version only fills the status bar.
fn server_version(
    con: &mut redis::Connection,
    cfg: &KvConfig,
    read_timeout: Duration,
) -> Result<String, String> {
    match redis::cmd("INFO").arg("server").query::<String>(con) {
        Ok(info) => Ok(match redis_version(&info) {
            Some(version) => format!("Redis {version}"),
            None => UNVERSIONED.to_owned(),
        }),
        Err(error) if refused_login(&error) || error.is_timeout() => {
            Err(connect_text(cfg, read_timeout, &error))
        }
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
/// set, and reports how the query ended. A line the parser
/// refuses, a line the gate refuses, or a reply the server answers with an error ends the query:
/// Redis has no rollback, so what came before it stands and what comes after it never goes out.
fn execute(
    open: &mut Connection,
    query_id: u64,
    script: &str,
    allow_write: bool,
    uplink: Uplink<'_>,
) -> Ended {
    let started = Instant::now();
    let guarded = open.config.read_only && !allow_write;
    let mut set_index = 0;
    let mut total_rows = 0;
    let mut failed: Option<String> = None;
    let mut lost = false;

    for line in script.lines() {
        if uplink.cancel.load(Ordering::Relaxed) {
            failed = Some(CANCELLED.to_owned());
            break;
        }
        if is_comment(line) {
            continue;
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
        let texts = words(&args);
        if guarded && let Err(refused) = check_read_only(&texts) {
            failed = Some(refused.to_string());
            break;
        }

        let mut command = redis::cmd(&texts[0]);
        for arg in &args[1..] {
            command.arg(arg);
        }
        let reply = match command.query::<Value>(&mut open.con) {
            Ok(reply) => reply,
            Err(error) => {
                let failure = Failure::of(&open.con, &error);
                lost = failure.lost;
                failed = Some(failure.message);
                break;
            }
        };

        let set = shape(&texts, &reply);
        total_rows += set.row_count() as u64;
        if !uplink.send(Event::ResultStarted {
            query_id,
            set_index,
            columns: set.columns().to_vec(),
        }) {
            return Ended::Gone;
        }
        if !uplink.send(Event::Rows {
            query_id,
            set_index,
            rows: set,
        }) {
            return Ended::Gone;
        }
        set_index += 1;

        // The server moved the session; the context event at the end of the query is what tells the
        // UI which database its next command runs in.
        if texts[0].eq_ignore_ascii_case("SELECT")
            && let Some(db) = texts.get(1).and_then(|arg| arg.parse::<i64>().ok())
        {
            open.db = db;
        }
    }

    // A query that failed part way can still have moved the session: the database the UI shows, and
    // files its next query under, has to follow the connection, not the line the query ended on.
    // A lost connection reports its database when it reopens.
    let reported = if let Some(message) = failed {
        uplink.send(Event::QueryFailed { query_id, message })
    } else {
        uplink.send(Event::QueryDone {
            query_id,
            elapsed: started.elapsed(),
            total_rows,
        })
    };
    if !reported {
        Ended::Gone
    } else if lost {
        Ended::Lost
    } else if report_context(open, uplink) {
        Ended::Reported
    } else {
        Ended::Gone
    }
}

/// How a query ended, and what that means for the connection it ran on.
enum Ended {
    /// Its result is reported and the connection is still there.
    Reported,
    /// Its failure is reported, and the connection is out of step with the server: it has to go.
    Lost,
    /// The UI went away; the Redis thread ends.
    Gone,
}

/// One page of a key's value: its rows, how many entries of the key they are, what the key holds,
/// where the next page starts, and what the server says about the key when this page opened it.
struct Page {
    set: ResultSet,
    entries: u64,
    total: Option<u64>,
    next: Option<KeyCursor>,
    header: Option<KeyHeader>,
}

/// Reads page `from` of `key` and ships it as one result set under `query_id`: the set opens with
/// the first page and every further page appends to it. Nothing here reads a whole collection or a
/// whole string — `HGETALL`, `SMEMBERS` and an unbounded `GET` are as unbounded as `KEYS`.
fn read_key(
    open: &mut Connection,
    query_id: u64,
    key: &str,
    kind: &str,
    from: KeyCursor,
    filter: &str,
    uplink: Uplink<'_>,
) -> Ended {
    let started = Instant::now();
    // A page the user asked for by cursor continues the set that is already on screen; only the
    // read that starts one opens it, so a page that fails midway leaves what came before it.
    let opens = matches!(from, KeyCursor::Start);
    let page = match read_page(open, key, kind, from, filter) {
        Ok(page) => page,
        Err(failure) => {
            let reported = uplink.send(Event::QueryFailed {
                query_id,
                message: failure.message,
            });
            return match (reported, failure.lost) {
                (false, _) => Ended::Gone,
                (true, true) => Ended::Lost,
                (true, false) => Ended::Reported,
            };
        }
    };
    if opens {
        let columns = page.set.columns().to_vec();
        if !uplink.send(Event::ResultStarted {
            query_id,
            set_index: 0,
            columns,
        }) {
            return Ended::Gone;
        }
    }
    // What the key is goes above what it holds: the header arrives with the read that asked for
    // it, so the row is drawn as the first rows are, and never asked for again.
    if let Some(header) = page.header
        && !uplink.send(Event::KeyHeader { query_id, header })
    {
        return Ended::Gone;
    }
    let total_rows = page.set.row_count() as u64;
    if !uplink.send(Event::Rows {
        query_id,
        set_index: 0,
        rows: page.set,
    }) || !uplink.send(Event::KeyPage {
        query_id,
        entries: page.entries,
        total: page.total,
        next: page.next,
    }) {
        return Ended::Gone;
    }
    if !uplink.send(Event::QueryDone {
        query_id,
        elapsed: started.elapsed(),
        total_rows,
    }) {
        return Ended::Gone;
    }
    Ended::Reported
}

/// Reads page `from` of `key`: what the server says about the key first, so the header row has its
/// figures and a long string has a length to cut at, then the page itself.
fn read_page(
    open: &mut Connection,
    key: &str,
    kind: &str,
    from: KeyCursor,
    filter: &str,
) -> Result<Page, Failure> {
    let kind = kind.to_ascii_lowercase();
    // The header is read by the read that opens the key, in one pipeline. A later page re-asks
    // only the count of the key, which is the total its status line divides by.
    let header = matches!(from, KeyCursor::Start)
        .then(|| read_header(open, key, &kind))
        .transpose()?;
    let size = match &header {
        Some(header) => header.length,
        None => match length_command(key, &kind) {
            None => None,
            Some(line) => count_of(&run_line(open, &line)?.1),
        },
    };
    // A string is one value, not a collection: its length decides whether the whole of it or its
    // first megabyte is read.
    if kind == "string" {
        let size = size.ok_or_else(|| {
            Failure::kept(format!("{key} is not a string the app can read: no length"))
        })?;
        let (words, reply) = run_line(open, &string_read(key, size))?;
        let entries = match &reply {
            Value::BulkString(bytes) => u64::try_from(bytes.len()).unwrap_or(u64::MAX),
            _ => 0,
        };
        return Ok(Page {
            set: shape(&words, &reply),
            entries,
            total: Some(size),
            next: None,
            header,
        });
    }
    let (words, reply) = run_line(open, &page_command(key, &kind, &from, filter))?;
    let entries = page_entries(&kind, &reply);
    let next = next_page(&kind, &from, &reply, size, entries);
    Ok(Page {
        // a stream reads as a timeline of its entries, every other collection as the rows its reply
        // lays out field by field
        set: if kind == "stream" {
            timeline(&reply)
        } else {
            shape(&words, &reply)
        },
        entries,
        total: size,
        next,
        header,
    })
}

/// Reads the hashes `keys` as one table under `query_id`: at most [`FOLDER_KEYS`] of them, each
/// with one `HSCAN k 0 COUNT 100` of its own, [`FOLDER_BATCH`] of those reads per pipeline. Nothing
/// here reads a whole hash with `HGETALL`, and the cancel flag is read before every pipeline.
fn read_folder(open: &mut Connection, query_id: u64, keys: &[String], uplink: Uplink<'_>) -> Ended {
    let started = Instant::now();
    let mut replies: Vec<Value> = Vec::new();
    for batch in folder_batches(keys) {
        if uplink.cancel.load(Ordering::Relaxed) {
            return end_folder(query_id, Failure::kept(CANCELLED.to_owned()), uplink);
        }
        let pipeline = match folder_pipeline(batch) {
            Ok(pipeline) => pipeline,
            Err(failure) => return end_folder(query_id, failure, uplink),
        };
        match pipeline.query::<Vec<Value>>(&mut open.con) {
            // an error reply stays in its own slot: a key that went away, or is no hash, costs its
            // own row and not the table of the folder
            Ok(got) => replies.extend(got),
            Err(error) => return end_folder(query_id, Failure::of(&open.con, &error), uplink),
        }
    }
    // one reply per key the read covered, in the order it asked for them
    let set = folder_table(&keys[..replies.len()], &replies);
    let total_rows = set.row_count() as u64;
    let columns = set.columns().to_vec();
    if !uplink.send(Event::ResultStarted {
        query_id,
        set_index: 0,
        columns,
    }) || !uplink.send(Event::Rows {
        query_id,
        set_index: 0,
        rows: set,
    }) || !uplink.send(Event::QueryDone {
        query_id,
        elapsed: started.elapsed(),
        total_rows,
    }) {
        return Ended::Gone;
    }
    Ended::Reported
}

/// Ends a folder read that failed: its words go to the tab that asked, and a connection out of step
/// with the server goes with it.
fn end_folder(query_id: u64, failure: Failure, uplink: Uplink<'_>) -> Ended {
    match uplink.send(Event::QueryFailed {
        query_id,
        message: failure.message,
    }) {
        false => Ended::Gone,
        true if failure.lost => Ended::Lost,
        true => Ended::Reported,
    }
}

/// The `HSCAN` reads of one batch of a folder table as one pipeline: the server answers every one,
/// so a folder of fifty hashes costs one round trip and not fifty.
fn folder_pipeline(keys: &[String]) -> Result<redis::Pipeline, Failure> {
    let mut pipeline = redis::pipe();
    pipeline.ignore_errors();
    for key in keys {
        let args = parse_line(&folder_read_command(key)).map_err(Failure::kept)?;
        pipeline.add_command(command_of(&args));
    }
    Ok(pipeline)
}

/// What the server says about `key`, read in one round trip.
fn read_header(open: &mut Connection, key: &str, kind: &str) -> Result<KeyHeader, Failure> {
    let replies: Vec<Value> = header_pipeline(key, kind)?
        .query(&mut open.con)
        .map_err(|error| Failure::of(&open.con, &error))?;
    Ok(key_header(key, kind, &replies))
}

/// The header reads of `key` as one pipeline: the count of its value when its type has one, then
/// `PTTL`, `MEMORY USAGE` and `OBJECT ENCODING`, and for a stream the groups that read it. Errors
/// stay replies in their own slot, so one command the login may not run costs only its own figure
/// instead of the whole header.
fn header_pipeline(key: &str, kind: &str) -> Result<redis::Pipeline, Failure> {
    let mut pipeline = redis::pipe();
    pipeline.ignore_errors();
    for line in header_commands(key, kind)
        .into_iter()
        .chain(groups_command(key, kind))
    {
        let args = parse_line(&line).map_err(Failure::kept)?;
        pipeline.add_command(command_of(&args));
    }
    Ok(pipeline)
}

/// The consumers of one group of a stream key, as `XINFO CONSUMERS` names them.
fn consumers(
    open: &mut Connection,
    key: &str,
    group: &str,
) -> Result<Vec<StreamConsumer>, Failure> {
    let (_, reply) = run_line(open, &consumers_command(key, group))?;
    Ok(stream_consumers(&reply))
}

/// Runs one command line the app built itself; the words are what [`shape`] classifies the reply by.
fn run_line(open: &mut Connection, line: &str) -> Result<(Vec<String>, Value), Failure> {
    let args = parse_line(line).map_err(Failure::kept)?;
    let reply = command_of(&args)
        .query::<Value>(&mut open.con)
        .map_err(|error| Failure::of(&open.con, &error))?;
    Ok((words(&args), reply))
}

/// The redis command for arguments the app built itself: the command name as text, the arguments as
/// the bytes `parse_line` read, so a key with bytes that are not UTF-8 in its name still addresses
/// itself.
fn command_of(args: &[Vec<u8>]) -> redis::Cmd {
    let mut command = redis::cmd(&words(args)[0]);
    for arg in &args[1..] {
        command.arg(arg);
    }
    command
}

/// The keys under `prefix`, each with its type: `SCAN` rounds until the cursor comes back to 0 or
/// [`SCAN_LIMIT`] keys are in hand, then one pipelined `TYPE` per key. The flag says whether the
/// cursor ran out on its own; a scan that stopped at the limit has keys left to find.
fn scan(
    open: &mut Connection,
    prefix: &str,
    uplink: Uplink<'_>,
) -> Result<(Vec<Item>, bool), Failure> {
    let mut pattern = glob_escape(&unescape(prefix));
    pattern.push(b'*');
    let mut keys: Vec<Vec<u8>> = Vec::new();
    let mut cursor = 0;
    let complete = loop {
        if uplink.cancel.load(Ordering::Relaxed) {
            return Err(Failure::kept(CANCELLED.to_owned()));
        }
        let (next, found): (u64, Vec<Vec<u8>>) = redis::cmd("SCAN")
            .arg(cursor)
            .arg("MATCH")
            .arg(pattern.as_slice())
            .arg("COUNT")
            .arg(SCAN_COUNT)
            .query(&mut open.con)
            .map_err(|error| Failure::of(&open.con, &error))?;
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
            .map_err(|error| Failure::of(&open.con, &error))?
    };

    Ok((
        keys.into_iter()
            .zip(kinds)
            .map(|(key, detail)| Item {
                name: escape_bytes(&key),
                detail,
            })
            .collect(),
        complete,
    ))
}

/// Samples up to `sample` keys in `SCAN` order, asks the server what each weighs, and aggregates.
/// Only `SCAN`, `DBSIZE`, `TYPE`, `MEMORY USAGE` and `TTL` go out, never `KEYS`; the cancel flag is
/// read before every round and every pipeline.
fn analyse(
    open: &mut Connection,
    sample: usize,
    uplink: Uplink<'_>,
) -> Result<Vec<ResultSet>, Failure> {
    let cancelled = || uplink.cancel.load(Ordering::Relaxed);
    let mut seen = HashSet::new();
    let mut keys: Vec<Vec<u8>> = Vec::new();
    let mut cursor = 0;
    loop {
        if cancelled() {
            return Err(Failure::kept(CANCELLED.to_owned()));
        }
        let (next, found): (u64, Vec<Vec<u8>>) = redis::cmd("SCAN")
            .arg(cursor)
            .arg("COUNT")
            .arg(SCAN_COUNT)
            .query(&mut open.con)
            .map_err(|error| Failure::of(&open.con, &error))?;
        keys.extend(found.into_iter().filter(|key| seen.insert(key.clone())));
        cursor = next;
        if cursor == 0 || keys.len() >= sample {
            break;
        }
    }
    keys.truncate(sample);

    let keyspace: u64 = redis::cmd("DBSIZE")
        .query(&mut open.con)
        .map_err(|error| Failure::of(&open.con, &error))?;
    let mut usages = Vec::with_capacity(keys.len());
    for chunk in keys.chunks(ANALYSE_CHUNK) {
        if cancelled() {
            return Err(Failure::kept(CANCELLED.to_owned()));
        }
        let mut pipeline = redis::pipe();
        for key in chunk {
            pipeline.cmd("TYPE").arg(key);
            pipeline.cmd("MEMORY").arg("USAGE").arg(key);
            pipeline.cmd("TTL").arg(key);
        }
        let replies: Vec<Value> = pipeline
            .query(&mut open.con)
            .map_err(|error| Failure::of(&open.con, &error))?;
        for (key, reply) in chunk.iter().zip(replies.chunks(3)) {
            if let Some(usage) = usage_of(key, reply) {
                usages.push(usage);
            }
        }
        std::thread::sleep(ANALYSE_PAUSE);
    }
    Ok(memory::report(&usages, keyspace))
}

/// One key's `TYPE`, `MEMORY USAGE` and `TTL` replies; `None` for a key that expired meanwhile.
fn usage_of(key: &[u8], replies: &[Value]) -> Option<KeyUsage> {
    let [kind, bytes, ttl] = replies else {
        return None;
    };
    let kind: String = redis::from_redis_value_ref(kind).ok()?;
    let bytes: u64 = redis::from_redis_value_ref(bytes).ok()?;
    let ttl: i64 = redis::from_redis_value_ref(ttl).ok()?;
    if kind == "none" || ttl == -2 {
        return None;
    }
    Some(KeyUsage {
        key: escape_bytes(key),
        kind,
        bytes,
        ttl: u64::try_from(ttl).ok(),
    })
}

/// Sends the result sets of one analysis and its end; false when the UI dropped its receiver.
fn report_sets(query_id: u64, sets: Vec<ResultSet>, started: Instant, uplink: Uplink<'_>) -> bool {
    let mut total_rows = 0;
    for (set_index, set) in sets.into_iter().enumerate() {
        total_rows += set.row_count() as u64;
        let columns = set.columns().to_vec();
        if !uplink.send(Event::ResultStarted {
            query_id,
            set_index,
            columns,
        }) || !uplink.send(Event::Rows {
            query_id,
            set_index,
            rows: set,
        }) {
            return false;
        }
    }
    uplink.send(Event::QueryDone {
        query_id,
        elapsed: started.elapsed(),
        total_rows,
    })
}

/// The glob characters of a `MATCH` pattern behind a backslash, so a folder of the key tree is
/// matched as written: a folder named `user*:` must not list every folder starting with `user`.
fn glob_escape(prefix: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(prefix.len());
    for &byte in prefix {
        if matches!(byte, b'*' | b'?' | b'[' | b']' | b'\\') {
            out.push(b'\\');
        }
        out.push(byte);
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

/// What the UI shows for a failed connect step: a server that never answered names host, port, the
/// seconds waited and the profile's TLS flag; any other error keeps [`error_text`].
fn connect_text(cfg: &KvConfig, waited: Duration, error: &RedisError) -> String {
    if !error.is_timeout() {
        return error_text(error);
    }
    let tls = if cfg.tls { "on" } else { "off" };
    format!(
        "No answer from {}:{} within {} s. Check TLS: this profile connects with TLS {tls}; Azure Cache for Redis needs TLS on port 6380.",
        cfg.host,
        cfg.port,
        waited.as_secs()
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kv::reply::FOLDER_BATCH;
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
                prefix: "osprey:".to_owned(),
            })
            .unwrap();

        let event = worker.events.recv_timeout(ANSWER_WITHIN).unwrap();
        assert!(
            matches!(event, Event::ScanFailed { request_id: 4, prefix, message }
                if prefix == "osprey:" && message == NOT_CONNECTED)
        );
    }

    // A key tab opens with a read of its own; without a connection it still answers under the query
    // it was asked under, or the tab waits on "running" for ever.
    #[test]
    fn read_key_without_a_connection_answers_its_own_query() {
        let worker = spawn(|| {});
        worker
            .commands
            .send(KvCommand::ReadKey {
                query_id: 9,
                key: "cache:user:1".to_owned(),
                kind: "hash".to_owned(),
                from: KeyCursor::Scan(42),
                filter: String::new(),
            })
            .unwrap();

        let event = worker.events.recv_timeout(ANSWER_WITHIN).unwrap();
        assert!(
            matches!(event, Event::QueryFailed { query_id: 9, message } if message == NOT_CONNECTED)
        );
    }

    // A folder table opens with a read of its own; without a connection it still answers under the
    // query it was asked under, or the tab waits on "running" for ever.
    #[test]
    fn a_folder_read_without_a_connection_answers_its_own_query() {
        let worker = spawn(|| {});
        worker
            .commands
            .send(KvCommand::FolderTable {
                query_id: 11,
                keys: vec!["shop:customer:1".to_owned()],
            })
            .unwrap();

        let event = worker.events.recv_timeout(ANSWER_WITHIN).unwrap();
        assert!(
            matches!(event, Event::QueryFailed { query_id: 11, message } if message == NOT_CONNECTED)
        );
    }

    // One batch of a folder table is one request: sent command by command, a folder of fifty hashes
    // pays fifty waits on the server and another client answers between them.
    #[test]
    fn one_batch_of_a_folder_table_goes_out_as_one_pipeline_of_bounded_hash_reads() {
        let keys: Vec<String> = (0..FOLDER_BATCH)
            .map(|n| format!("shop:customer:{n}"))
            .collect();
        let packed = |keys: &[String]| {
            let pipeline = folder_pipeline(keys)
                .unwrap_or_else(|failure| panic!("a folder read: {}", failure.message));
            String::from_utf8(pipeline.get_packed_pipeline()).unwrap()
        };

        let batch = packed(&keys);
        assert_eq!(
            batch.lines().filter(|line| line.starts_with('*')).count(),
            FOLDER_BATCH,
            "one bounded read per hash in one request: {batch}"
        );
        assert!(
            batch.contains("$3\r\n100\r\n"),
            "each read asks for the fields one table shows: {batch}"
        );
        assert!(
            !batch.contains("HGETALL"),
            "a folder read never asks a hash for all of it: {batch}"
        );
    }

    // The header goes out as one pipeline, in the order `key_header` reads the replies back: sent
    // one by one, a key pays four waits on the server, another client can answer between them, and
    // the replies no longer line up with the slots the figures are taken from.
    #[test]
    fn the_header_reads_go_out_as_one_pipeline_in_the_order_they_are_parsed() {
        let packed = |key: &str, kind: &str| {
            let pipeline = header_pipeline(key, kind)
                .unwrap_or_else(|failure| panic!("a {kind} header: {}", failure.message));
            String::from_utf8(pipeline.get_packed_pipeline()).unwrap()
        };

        // One buffer is one request. Its commands start at a `*` line and their arguments go
        // between those lines as `$len` bulk strings; none of these keys holds a newline.
        let hash = packed("cache:user:1", "hash");
        assert_eq!(
            hash.lines()
                .filter(|line| line.starts_with('*'))
                .collect::<Vec<_>>(),
            ["*2", "*2", "*3", "*3"],
            "four commands in one request: {hash}"
        );
        let mut at = 0;
        for word in ["HLEN", "PTTL", "MEMORY", "USAGE", "OBJECT", "ENCODING"] {
            let found = hash[at..].find(word).unwrap_or_else(|| {
                panic!("{word} is missing from the header pipeline, or out of order: {hash}");
            });
            at += found + word.len();
        }

        let uncounted = packed("k", "");
        assert_eq!(
            uncounted
                .lines()
                .filter(|line| line.starts_with('*'))
                .count(),
            3,
            "a type with no count to give asks for three: {uncounted}"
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

    // A key that expired between SCAN and the pipeline answers nil or "none"; weighing it as 0 bytes
    // would rank a ghost, and a TTL of -1 read as a number would empty the no-TTL table.
    #[test]
    fn usage_of_drops_vanished_keys_and_maps_no_expiry_to_none() {
        let reply = |kind: &str, bytes: Option<i64>, ttl: i64| {
            [
                Value::SimpleString(kind.to_owned()),
                bytes.map_or(Value::Nil, Value::Int),
                Value::Int(ttl),
            ]
        };
        let kept = usage_of(b"a", &reply("hash", Some(64), -1)).unwrap();
        assert_eq!(
            (kept.kind.as_str(), kept.bytes, kept.ttl),
            ("hash", 64, None)
        );
        assert_eq!(
            usage_of(b"a", &reply("string", Some(8), 30)).unwrap().ttl,
            Some(30)
        );
        assert_eq!(
            usage_of(&[0xff], &reply("string", Some(8), 30))
                .unwrap()
                .key,
            "\\xff",
            "a binary key is shown escaped"
        );
        assert_eq!(usage_of(b"a", &reply("none", None, -2)), None);
        assert_eq!(usage_of(b"a", &reply("string", None, 30)), None);
        assert_eq!(usage_of(b"a", &reply("string", Some(8), -2)), None);
    }

    // A folder named with MATCH metacharacters or binary bytes must match itself only: an unescaped
    // `*` lists the neighbours, a byte mangled to text lists nothing.
    #[test]
    fn glob_escape_escapes_the_metacharacters_and_keeps_other_bytes() {
        assert_eq!(glob_escape(b"a*?[]\\\xff:"), b"a\\*\\?\\[\\]\\\\\xff:");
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

    /// A local listener on a free port and a config pointing at it.
    fn silent_server() -> (std::net::TcpListener, KvConfig) {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        (listener, config_to(port))
    }

    // A server that accepts TCP and stays silent (TLS mismatch) must not leak `os error 11`, and the
    // Test button and the real connect must word it the same.
    #[test]
    fn a_silent_server_gets_the_same_no_answer_text_from_test_and_connect() {
        let (listener, config) = silent_server();
        let budget = Duration::from_secs(1);
        let tested = test_connect_within(&config, budget, budget).unwrap_err();
        let opened = connect_within(&config, budget, budget)
            .map(|_| ())
            .unwrap_err();
        drop(listener);
        assert_eq!(tested, opened);
        assert_eq!(
            tested,
            format!(
                "No answer from 127.0.0.1:{} within 1 s. Check TLS: this profile connects with TLS off; Azure Cache for Redis needs TLS on port 6380.",
                config.port
            )
        );
        assert!(!tested.contains("os error"));
    }

    // The hint must report the profile's TLS flag, not a fixed "off".
    #[test]
    fn a_silent_server_names_tls_on_for_a_tls_profile() {
        let _ = rustls::crypto::aws_lc_rs::default_provider().install_default();
        let (listener, config) = silent_server();
        let config = KvConfig {
            tls: true,
            ..config
        };
        let budget = Duration::from_secs(1);
        let message = test_connect_within(&config, budget, budget).unwrap_err();
        drop(listener);
        assert!(
            message.contains("this profile connects with TLS on;"),
            "{message}"
        );
    }

    // A refused login must keep the server's own words, not be taken for a timeout.
    #[test]
    fn a_refused_login_keeps_the_servers_text() {
        use std::io::{Read, Write};
        let (listener, config) = silent_server();
        std::thread::spawn(move || {
            if let Ok((mut socket, _)) = listener.accept() {
                let mut buf = [0u8; 512];
                let _ = socket.read(&mut buf);
                // The client may pipeline several commands at connect; refuse every one.
                let _ =
                    socket.write_all(b"-NOAUTH Authentication required.\r\n".repeat(4).as_slice());
                let _ = socket.read(&mut buf);
            }
        });
        let budget = Duration::from_secs(2);
        let message = connect_within(&config, budget, budget)
            .map(|_| ())
            .unwrap_err();
        assert_eq!(message, "NOAUTH Authentication required.");
    }
}
