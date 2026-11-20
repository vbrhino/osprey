//! The DB thread: connecting, enforcing read-only, running batches, streaming rows, asking the
//! server for execution plans, stopping a query the UI cancels, listing the catalog, reading the
//! source of an object, reporting which database the connection is in.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc::{Receiver, Sender};
use std::time::{Duration, Instant};

use futures_util::TryStreamExt;
use tiberius::{Client, Column, ColumnType, QueryItem, Row};
use tokio::net::TcpStream;
use tokio::time::timeout;
use tokio_util::compat::{Compat, TokioAsyncWriteCompatExt};

use crate::conn::config::{ConnConfig, DbKey};
use crate::db::catalog::{self, Node, quote_ident};
use crate::db::health;
use crate::db::protocol::{Batcher, Command, Event};
use crate::engine::Uplink;
use crate::model::cell::write_cell;
use crate::model::result::{CapacityError, ColumnMeta};
use crate::sql::batch::split_batches;
use crate::sql::lex::{TokenKind, tokenize};
use crate::sql::readonly::check_read_only;

/// How long one connect attempt may take before the UI is told it timed out.
pub(super) const CONNECT_TIMEOUT: Duration = Duration::from_secs(10);
/// How long a wait for the server may go by between two looks at the cancel flag.
const CANCEL_POLL: Duration = Duration::from_millis(50);
/// What the UI is told about a query it cancelled itself.
const CANCELLED: &str = "cancelled";
/// What a failed command adds when its connection did not survive the failure.
const LOST: &str = "the connection was lost, reconnecting on the next run";
/// What a command says when the lost connection it needed could not reopen, ahead of the reason.
const RECONNECT_FAILED: &str = "reconnecting failed";
/// What a health poll says while the connection waits to be reopened by the next run.
const HEALTH_LOST: &str = "the connection was lost";
/// Asks a connection whose fixed read failed whether it still answers.
const ALIVE_QUERY: &str = "SELECT 1";
/// Opens the backstop transaction a read-only connection runs its batches in.
const BEGIN_TRANSACTION: &str = "BEGIN TRANSACTION";
/// Closes that transaction again, undoing whatever the batches did to it.
const ROLLBACK_TRANSACTION: &str = "IF @@TRANCOUNT > 0 ROLLBACK TRANSACTION";
/// Asks the server for the plan of every batch it is sent, compiling them without running them.
const SHOWPLAN_XML_ON: &str = "SET SHOWPLAN_XML ON";
/// Takes the server back to running the batches it is sent.
const SHOWPLAN_XML_OFF: &str = "SET SHOWPLAN_XML OFF";
/// The batch that makes the server report reads and times as messages.
const STATISTICS_IO_TIME_ON: &str = "SET STATISTICS IO, TIME ON";
/// The batch that stops those messages.
const STATISTICS_IO_TIME_OFF: &str = "SET STATISTICS IO, TIME OFF";
/// Asks the server for the plan of every batch it runs, next to the rows of that run; a SELECT over
/// no object is never planned, so it reports no plan for it.
const STATISTICS_XML_ON: &str = "SET STATISTICS XML ON";
/// Takes the server back to running batches without reporting their plans.
const STATISTICS_XML_OFF: &str = "SET STATISTICS XML OFF";
/// The one column of a result set the server sends a plan XML document in.
const SHOWPLAN_COLUMN: &str = "Microsoft SQL Server 2005 XML Showplan";
/// The word every SET that changes the plan request starts with.
const SHOWPLAN_WORD: &str = "SHOWPLAN";
/// The server and database the connection runs in, as the server itself names them.
const CONTEXT_QUERY: &str = "SELECT CAST(SERVERPROPERTY('ServerName') AS nvarchar(128)), DB_NAME()";
/// Rows one `Rows` event carries at most.
const CHUNK_ROWS: usize = 2_000;
/// How long a chunk of fewer than [`CHUNK_ROWS`] rows may wait for more of them.
const CHUNK_AGE: Duration = Duration::from_millis(50);

/// The channels to the DB thread, and the flags the UI steers the running query with.
pub struct WorkerHandle {
    /// Send requests to the DB thread here.
    pub commands: Sender<Command>,
    /// Read what happened on the DB thread from here.
    pub events: Receiver<Event>,
    /// Set by the UI; cancels the running query.
    pub cancel: Arc<AtomicBool>,
    /// Set by the UI; the rows a run may read before it pauses, `u64::MAX` for no limit.
    pub allowance: Arc<AtomicU64>,
}

/// Starts the DB thread. `notify` is called after every event sent (UI passes ctx.request_repaint).
pub fn spawn(notify: impl Fn() + Send + 'static) -> WorkerHandle {
    spawn_with_connect_timeout(notify, CONNECT_TIMEOUT)
}

/// `spawn`, with `connect_timeout` as the connect budget instead of [`CONNECT_TIMEOUT`].
fn spawn_with_connect_timeout(
    notify: impl Fn() + Send + 'static,
    connect_timeout: Duration,
) -> WorkerHandle {
    let (commands, cmd_rx) = std::sync::mpsc::channel();
    let (evt_tx, events) = std::sync::mpsc::channel();
    let cancel = Arc::new(AtomicBool::new(false));
    let handle_cancel = Arc::clone(&cancel);
    let allowance = Arc::new(AtomicU64::new(u64::MAX));
    let handle_allowance = Arc::clone(&allowance);
    std::thread::spawn(move || run(cmd_rx, evt_tx, cancel, allowance, notify, connect_timeout));
    WorkerHandle {
        commands,
        events,
        cancel: handle_cancel,
        allowance: handle_allowance,
    }
}

/// Why a connect attempt failed; the message is what the UI shows the user.
#[derive(Debug, thiserror::Error)]
pub(super) enum ConnectError {
    #[error(transparent)]
    Io(#[from] std::io::Error),
    #[error(transparent)]
    Driver(#[from] tiberius::error::Error),
    #[error("SELECT @@VERSION returned no version")]
    NoVersion,
}

/// Owns the connection until the UI goes away, handling one command at a time.
fn run(
    cmd_rx: Receiver<Command>,
    evt_tx: Sender<Event>,
    cancel: Arc<AtomicBool>,
    allowance: Arc<AtomicU64>,
    notify: impl Fn() + Send + 'static,
    connect_timeout: Duration,
) {
    let runtime = match tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
    {
        Ok(runtime) => runtime,
        Err(e) => {
            // Deliberate: the thread's last word, and no other Event says it never started.
            let uplink = Uplink {
                events: &evt_tx,
                notify: &notify,
                cancel: &cancel,
            };
            uplink.send(Event::ConnectFailed {
                message: e.to_string(),
            });
            return;
        }
    };

    let mut slot = Slot::Closed;
    while let Ok(cmd) = cmd_rx.recv() {
        let uplink = Uplink {
            events: &evt_tx,
            notify: &notify,
            cancel: &cancel,
        };
        if !runtime.block_on(handle(cmd, &mut slot, uplink, connect_timeout, &allowance)) {
            break;
        }
    }
}

/// An open connection and what belongs to it: the settings it was opened with, kept to reopen it
/// without the UI, and the database the server last reported for it. Its password never leaves this
/// struct and is never formatted.
struct Connection {
    client: Client<Compat<TcpStream>>,
    config: ConnConfig,
    /// `None` until the server has answered the context query on this connection.
    context: Option<DbKey>,
    /// The second connection the fixed reads of the explorer, the catalog and the health report run
    /// on, so a session option the user set (`ROWCOUNT`, `SHOWPLAN_*`, `TEXTSIZE`) cannot bend them.
    reader: Option<Reader>,
}

/// The connection of the fixed reads and the database it last switched into.
struct Reader {
    client: Client<Compat<TcpStream>>,
    database: Option<String>,
}

/// What the DB thread holds between two commands.
enum Slot {
    /// No connection: none was opened, the UI closed it, or it could not reopen.
    Closed,
    /// A connection commands run on.
    Open(Box<Connection>),
    /// A connection whose socket broke: its settings and last known database, which the next
    /// command that needs the server reopens it with.
    Lost {
        config: Box<ConnConfig>,
        context: Option<DbKey>,
    },
}

impl Slot {
    /// The open connection, if there is one.
    fn open(&mut self) -> Option<&mut Connection> {
        match self {
            Slot::Open(connection) => Some(connection.as_mut()),
            Slot::Closed | Slot::Lost { .. } => None,
        }
    }

    /// The open connection taken out of the slot, which is left closed.
    fn take(&mut self) -> Option<Connection> {
        match std::mem::replace(self, Slot::Closed) {
            Slot::Open(connection) => Some(*connection),
            other => {
                *self = other;
                None
            }
        }
    }

    /// Marks the connection lost, keeping what reopening it takes; its client and socket are dropped.
    fn lose(&mut self, connection: Connection) {
        *self = Slot::Lost {
            config: Box::new(connection.config),
            context: connection.context,
        };
    }
}

/// How a command finds its connection after a reopen of a lost one was tried.
enum Revived {
    /// The slot holds an open connection, or none that the command could reopen.
    Ready,
    /// Reopening failed for this reason; the slot is closed.
    Failed(String),
    /// The UI went away; the DB thread ends.
    Gone,
}

/// Whether `cmd` reopens a lost connection before it runs. A health poll is not the user asking for
/// the server: it may not reopen a connection the user is not using, nor close it while the network
/// is still down.
fn reopens(cmd: &Command) -> bool {
    !matches!(
        cmd,
        Command::Connect(_) | Command::Health | Command::Disconnect | Command::Shutdown
    )
}

/// The event `cmd` fails with, carrying `message`; `None` for a command that does not reopen a lost
/// connection.
fn failure_of(cmd: &Command, message: String) -> Option<Event> {
    match cmd {
        Command::Execute { query_id, .. } | Command::Explain { query_id, .. } => {
            Some(Event::QueryFailed {
                query_id: *query_id,
                message,
            })
        }
        Command::Explore { request_id, node } => Some(Event::ExploreFailed {
            request_id: *request_id,
            node: node.clone(),
            message,
        }),
        Command::Definition { request_id, .. } => Some(Event::DefinitionFailed {
            request_id: *request_id,
            message,
        }),
        Command::TableDetails { request_id, .. } => Some(Event::TableDetailsFailed {
            request_id: *request_id,
            message,
        }),
        Command::SlowFacts { request_id, .. } => Some(Event::SlowFactsFailed {
            request_id: *request_id,
        }),
        Command::ScriptSubject { request_id, .. } => Some(Event::ScriptSubjectFailed {
            request_id: *request_id,
            message,
        }),
        Command::Search {
            request_id,
            database,
            ..
        } => Some(Event::SearchFailed {
            request_id: *request_id,
            database: database.clone(),
            message,
        }),
        Command::ReadSchema { request_id, .. } => Some(Event::SchemaFailed {
            request_id: *request_id,
            message,
        }),
        Command::UseDatabase(database) | Command::LoadCatalog { database } => {
            Some(Event::UseFailed {
                database: database.clone(),
                message,
            })
        }
        Command::Connect(_) | Command::Health | Command::Disconnect | Command::Shutdown => None,
    }
}

/// Reopens a lost connection once, with the settings it was opened with, back in the database it was
/// in. The UI is told `Connected`, which reloads its tree, then the database it is in. A reopen
/// that fails leaves the slot closed and its reason with the caller.
async fn revive(slot: &mut Slot, connect_timeout: Duration, uplink: Uplink<'_>) -> Revived {
    let lost = std::mem::replace(slot, Slot::Closed);
    let Slot::Lost { config, context } = lost else {
        *slot = lost;
        return Revived::Ready;
    };
    let database = context.map(|key| key.database);
    let (mut reopened, server) =
        match reopen(*config, database.as_deref(), connect_timeout, uplink.cancel).await {
            Ok(reopened) => reopened,
            Err(reason) => return Revived::Failed(reason),
        };
    if !uplink.send(Event::Connected { server }) {
        return Revived::Gone;
    }
    // `Connected` makes the UI forget the confirm-before-write settings of the database it was in;
    // the context it is told after it reads them back, so it is told even when nothing moved.
    let kept = report_context(&mut reopened, uplink).await;
    *slot = Slot::Open(Box::new(reopened));
    if kept { Revived::Ready } else { Revived::Gone }
}

/// `message`, the failure of a fixed read on the open connection, after a look at whether that
/// connection survived it. The reads of the catalog and the health report fail as text, which says
/// nothing of the socket; a client whose socket broke would fail every later command, so one round
/// trip asks, and a connection that did not answer it is marked lost. A read the UI cancelled says
/// nothing of the main connection, which it never touched.
async fn checked(slot: &mut Slot, message: String, cancel: &AtomicBool) -> String {
    if message == CANCELLED {
        return message;
    }
    let Some(mut connection) = slot.take() else {
        return message;
    };
    match drain(&mut connection.client, ALIVE_QUERY, cancel).await {
        Err(error) if loses_connection(&error) => {
            slot.lose(connection);
            format!("{message}; {LOST}")
        }
        Err(QueryError::Cancelled) => {
            slot.lose(connection);
            format!("{message}; {CANCELLED}")
        }
        _ => {
            *slot = Slot::Open(Box::new(connection));
            message
        }
    }
}

/// Runs a fixed read on the connection of the fixed reads, opened on first use and moved into the
/// database the main connection is in, so reads that follow the current database see what the user
/// sees. A set `cancel` flag ends the read, whatever it waits for, with the text the UI shows for a
/// cancel; the half-read connection of the fixed reads is then left for the caller to drop.
async fn read<T>(
    connection: &mut Connection,
    cancel: &AtomicBool,
    fixed: impl AsyncFnOnce(&mut Client<Compat<TcpStream>>) -> Result<T, String>,
) -> Result<T, String> {
    let work = async {
        let client = reader(connection, cancel).await?;
        fixed(client).await
    };
    cancellable(work, cancel)
        .await
        .unwrap_or_else(|| Err(CANCELLED.to_owned()))
}

/// The answer to a catalog read that failed: the message as the user reads it, checked against the
/// connection the worker still has, under the node that was asked.
async fn explore_failed(
    slot: &mut Slot,
    request_id: u64,
    node: Node,
    message: String,
    cancel: &AtomicBool,
) -> Event {
    Event::ExploreFailed {
        request_id,
        node,
        message: checked(slot, message, cancel).await,
    }
}

/// The connection of the fixed reads, opened on first use and moved into the database the main
/// connection is in.
async fn reader<'a>(
    connection: &'a mut Connection,
    cancel: &AtomicBool,
) -> Result<&'a mut Client<Compat<TcpStream>>, String> {
    if connection.reader.is_none() {
        let (client, _) = connect(&connection.config)
            .await
            .map_err(|error| error.to_string())?;
        connection.reader = Some(Reader {
            client,
            database: None,
        });
    }
    let wanted = connection.context.as_ref().map(|key| key.database.as_str());
    let Some(reader) = connection.reader.as_mut() else {
        return Err("the reading connection is not open".to_owned());
    };
    if let Some(database) = wanted
        && reader.database.as_deref() != Some(database)
    {
        let batch = format!("USE {}", quote_ident(database));
        drain(&mut reader.client, &batch, cancel)
            .await
            .map_err(|error| error.to_string())?;
        reader.database = Some(database.to_owned());
    }
    Ok(&mut reader.client)
}

/// Drops the reading connection after a failed read, so the next read opens a fresh one.
fn forget_failed_reader<T>(connection: &mut Connection, read: &Result<T, String>) {
    if read.is_err() {
        connection.reader = None;
    }
}

/// Opens a connection with `config` and `USE`s into `database`; the server's version line comes
/// with it. A database it cannot open is no failure of the connection: the context query that
/// follows names the one it landed in.
async fn reopen(
    config: ConnConfig,
    database: Option<&str>,
    connect_timeout: Duration,
    cancel: &AtomicBool,
) -> Result<(Connection, String), String> {
    let (client, server) = match timeout(connect_timeout, connect(&config)).await {
        Ok(Ok(opened)) => opened,
        Ok(Err(error)) => return Err(error.to_string()),
        Err(_) => return Err(no_answer_text(&config, connect_timeout)),
    };
    let mut connection = Connection {
        client,
        config,
        context: None,
        reader: None,
    };
    if let Some(database) = database {
        let _ = use_database(&mut connection, database, cancel).await;
    }
    Ok((connection, server))
}

/// Handles one command; false means the UI dropped its receiver and the thread should end.
async fn handle(
    cmd: Command,
    slot: &mut Slot,
    uplink: Uplink<'_>,
    connect_timeout: Duration,
    allowance: &AtomicU64,
) -> bool {
    // A flag set for a command that already ended may not cancel this one.
    uplink.cancel.store(false, Ordering::Relaxed);
    if reopens(&cmd) {
        match revive(slot, connect_timeout, uplink).await {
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
        // the UI, which was told it failed, could still run a query on.
        Command::Connect(cfg) => {
            *slot = Slot::Closed;
            match timeout(connect_timeout, connect(&cfg)).await {
                Ok(Ok((client, server))) => {
                    if !uplink.send(Event::Connected { server }) {
                        return false;
                    }
                    let mut opened = Connection {
                        client,
                        config: cfg,
                        context: None,
                        reader: None,
                    };
                    let kept = report_context(&mut opened, uplink).await;
                    *slot = Slot::Open(Box::new(opened));
                    kept
                }
                Ok(Err(e)) => uplink.send(Event::ConnectFailed {
                    message: e.to_string(),
                }),
                Err(_) => uplink.send(Event::ConnectFailed {
                    message: no_answer_text(&cfg, connect_timeout),
                }),
            }
        }
        Command::Execute {
            query_id,
            sql,
            allow_write,
            statistics,
        } => {
            // The single-use override: for this command alone the gate and the backstop transaction
            // stay closed, whatever the connection itself allows.
            let guarded = slot
                .open()
                .is_some_and(|open| open.config.read_only && !allow_write);
            let script = Script {
                query_id,
                sql,
                guarded,
                plans: if statistics {
                    Plans::Statistics
                } else {
                    Plans::None
                },
            };
            query(slot, script, connect_timeout, allowance, uplink).await
        }
        // An estimated plan never reaches the server as a run, so the read-only gate has nothing to
        // refuse; its batches still go inside the backstop transaction. An actual plan is a run:
        // gate and backstop as for `Execute`, and no write override comes with it.
        Command::Explain {
            query_id,
            sql,
            actual,
        } => {
            let guarded = slot.open().is_some_and(|open| open.config.read_only);
            let plans = if actual {
                Plans::Actual
            } else {
                Plans::Estimated
            };
            let script = Script {
                query_id,
                sql,
                guarded,
                plans,
            };
            query(slot, script, connect_timeout, allowance, uplink).await
        }
        // No context query after it: the explorer reads databases other than the current one, and
        // the UI would reload its history and favorites over a database nothing moved to.
        Command::Explore { request_id, node } => match slot.open() {
            None => uplink.send(Event::ExploreFailed {
                request_id,
                node,
                message: "not connected".to_owned(),
            }),
            Some(connection) => {
                let answer = match node {
                    // One database, one list of its objects; every other node lists `Item`s. The
                    // read differs, the failure of either is reported the same way.
                    Node::Contents { database } => {
                        let listed = read(connection, uplink.cancel, async |client| {
                            catalog::contents(client, &database).await
                        })
                        .await;
                        forget_failed_reader(connection, &listed);
                        match listed {
                            Ok(objects) => Event::Contents {
                                request_id,
                                database,
                                objects,
                            },
                            Err(message) => {
                                explore_failed(
                                    slot,
                                    request_id,
                                    Node::Contents { database },
                                    message,
                                    uplink.cancel,
                                )
                                .await
                            }
                        }
                    }
                    node => {
                        let listed = read(connection, uplink.cancel, async |client| {
                            catalog::children(client, &node).await
                        })
                        .await;
                        forget_failed_reader(connection, &listed);
                        match listed {
                            Ok(items) => Event::Explored {
                                request_id,
                                node,
                                items,
                            },
                            Err(message) => {
                                explore_failed(slot, request_id, node, message, uplink.cancel).await
                            }
                        }
                    }
                };
                uplink.send(answer)
            }
        },
        Command::UseDatabase(database) => match slot.take() {
            None => uplink.send(Event::UseFailed {
                database,
                message: "not connected".to_owned(),
            }),
            Some(mut connection) => {
                match use_database(&mut connection, &database, uplink.cancel).await {
                    Ok(()) => {
                        let kept = report_context(&mut connection, uplink).await;
                        *slot = Slot::Open(Box::new(connection));
                        kept
                    }
                    Err(error) if loses_connection(&error) => {
                        slot.lose(connection);
                        uplink.send(Event::UseFailed {
                            database,
                            message: format!("{error}; {LOST}"),
                        })
                    }
                    Err(error) => {
                        *slot = Slot::Open(Box::new(connection));
                        uplink.send(Event::UseFailed {
                            database,
                            message: error.to_string(),
                        })
                    }
                }
            }
        },
        // No context query after either of these: both read a database named in the command, with
        // every name in the query qualified to it, so the session never moves.
        Command::Definition {
            request_id,
            database,
            schema,
            object,
        } => match slot.open() {
            None => uplink.send(Event::DefinitionFailed {
                request_id,
                message: "not connected".to_owned(),
            }),
            Some(connection) => {
                let read = read(connection, uplink.cancel, async |client| {
                    catalog::definition(client, &database, &schema, &object).await
                })
                .await;
                forget_failed_reader(connection, &read);
                let answer = match read {
                    Ok(text) => Event::Definition { request_id, text },
                    Err(message) => Event::DefinitionFailed {
                        request_id,
                        message: checked(slot, message, uplink.cancel).await,
                    },
                };
                uplink.send(answer)
            }
        },
        Command::TableDetails {
            request_id,
            database,
            schema,
            table,
        } => match slot.open() {
            None => uplink.send(Event::TableDetailsFailed {
                request_id,
                message: "not connected".to_owned(),
            }),
            Some(connection) => {
                let read = read(connection, uplink.cancel, async |client| {
                    catalog::table_details(client, &database, &schema, &table).await
                })
                .await;
                forget_failed_reader(connection, &read);
                let answer = match read {
                    Ok(details) => Event::TableDetails {
                        request_id,
                        details: Box::new(details),
                    },
                    Err(message) => Event::TableDetailsFailed {
                        request_id,
                        message: checked(slot, message, uplink.cancel).await,
                    },
                };
                uplink.send(answer)
            }
        },
        Command::SlowFacts {
            request_id,
            database,
            schema,
            table,
            rows,
        } => match slot.open() {
            None => uplink.send(Event::SlowFactsFailed { request_id }),
            Some(connection) => {
                let read = read(connection, uplink.cancel, async |client| {
                    catalog::table_facts(client, &database, &schema, &table, rows).await
                })
                .await;
                forget_failed_reader(connection, &read);
                uplink.send(match read {
                    Ok(facts) => Event::SlowFacts {
                        request_id,
                        facts: Box::new(facts),
                    },
                    Err(message) => {
                        // the connection is still drained: a facts read that died has to leave the
                        // slot knowing it died, even though the guard keeps the reason to itself.
                        checked(slot, message, uplink.cancel).await;
                        Event::SlowFactsFailed { request_id }
                    }
                })
            }
        },
        Command::ScriptSubject {
            request_id,
            database,
            schema,
            object,
        } => match slot.open() {
            None => uplink.send(Event::ScriptSubjectFailed {
                request_id,
                message: "not connected".to_owned(),
            }),
            Some(connection) => {
                let read = read(connection, uplink.cancel, async |client| {
                    catalog::script_subject(client, &database, &schema, &object).await
                })
                .await;
                forget_failed_reader(connection, &read);
                let answer = match read {
                    Ok(subject) => Event::ScriptSubject {
                        request_id,
                        subject: Box::new(subject),
                    },
                    Err(message) => Event::ScriptSubjectFailed {
                        request_id,
                        message: checked(slot, message, uplink.cancel).await,
                    },
                };
                uplink.send(answer)
            }
        },
        Command::Search {
            request_id,
            database,
            term,
        } => match slot.open() {
            None => uplink.send(Event::SearchFailed {
                request_id,
                database,
                message: "not connected".to_owned(),
            }),
            Some(connection) => {
                let read = read(connection, uplink.cancel, async |client| {
                    catalog::search(client, &database, &term).await
                })
                .await;
                forget_failed_reader(connection, &read);
                uplink.send(match read {
                    Ok(hits) => Event::SearchHits {
                        request_id,
                        database,
                        hits,
                    },
                    Err(message) => Event::SearchFailed {
                        request_id,
                        database,
                        message: checked(slot, message, uplink.cancel).await,
                    },
                })
            }
        },
        Command::ReadSchema {
            request_id,
            database,
        } => match slot.open() {
            None => uplink.send(Event::SchemaFailed {
                request_id,
                message: "not connected".to_owned(),
            }),
            Some(connection) => {
                let read = read(connection, uplink.cancel, async |client| {
                    catalog::schema(client, &database).await
                })
                .await;
                forget_failed_reader(connection, &read);
                uplink.send(match read {
                    Ok(objects) => Event::Schema {
                        request_id,
                        objects,
                    },
                    Err(message) => Event::SchemaFailed {
                        request_id,
                        message: checked(slot, message, uplink.cancel).await,
                    },
                })
            }
        },
        // A catalog that could not be read has no event of its own to fail with; `UseFailed` is what
        // the status line shows for a database this connection cannot read.
        Command::LoadCatalog { database } => match slot.open() {
            None => uplink.send(Event::UseFailed {
                database,
                message: "not connected".to_owned(),
            }),
            Some(connection) => {
                let read = read(connection, uplink.cancel, async |client| {
                    catalog::catalog(client, &database).await
                })
                .await;
                forget_failed_reader(connection, &read);
                match read {
                    Ok(objects) => uplink.send(Event::Catalog { database, objects }),
                    Err(message) => {
                        let message = checked(slot, message, uplink.cancel).await;
                        uplink.send(Event::UseFailed { database, message })
                    }
                }
            }
        },
        // Fixed reads like the catalog queries: outside the read-only gate, no context query after.
        Command::Health => match slot {
            Slot::Closed => uplink.send(Event::HealthFailed("not connected".to_owned())),
            Slot::Lost { .. } => uplink.send(Event::HealthFailed(HEALTH_LOST.to_owned())),
            Slot::Open(connection) => {
                let read = read(connection, uplink.cancel, async |client| {
                    health::read(client).await
                })
                .await;
                forget_failed_reader(connection, &read);
                uplink.send(match read {
                    Ok(health) => Event::Health(health),
                    Err(message) => {
                        Event::HealthFailed(checked(slot, message, uplink.cancel).await)
                    }
                })
            }
        },
        Command::Disconnect => {
            *slot = Slot::Closed;
            uplink.send(Event::Disconnected)
        }
        Command::Shutdown => false,
    }
}

/// One script to run: the query it reports under, its text, whether the gate and the backstop
/// guard it, and which plans the server is asked for.
struct Script {
    query_id: u64,
    sql: String,
    guarded: bool,
    plans: Plans,
}

/// Runs one script on the connection it takes out of its slot, gated and backstopped while
/// `guarded`, and reports how it ended; false means the UI dropped its receiver. `plans` asks the
/// server for the plan of the script, estimated or of a real run; the run pauses at `allowance`.
async fn query(
    slot: &mut Slot,
    script: Script,
    connect_timeout: Duration,
    allowance: &AtomicU64,
    uplink: Uplink<'_>,
) -> bool {
    let Script {
        query_id,
        sql,
        guarded,
        plans,
    } = script;
    // A flag set for a query that already ended, or for none at all, may not eat this one.
    uplink.cancel.store(false, Ordering::Relaxed);
    // The connection is held out of its slot for the length of its query: a cancel hands it to the
    // reconnect, which may leave the UI without one.
    let Some(mut open) = slot.take() else {
        return uplink.send(Event::QueryFailed {
            query_id,
            message: "not connected".to_owned(),
        });
    };
    // Refused before a single byte of the script goes out: a batch that ran already wrote. An
    // estimated plan is not a run, so the gate is not asked about it — except in a script that
    // changes the plan request itself, which would run with nothing gating it, on any connection.
    let refused = if !plans.runs() {
        check_estimated_script(&sql).err()
    } else if guarded {
        check_read_only(&sql)
            .err()
            .map(|refused| refused.to_string())
    } else {
        None
    };
    if let Some(refused) = refused {
        *slot = Slot::Open(Box::new(open));
        return uplink.send(Event::QueryFailed {
            query_id,
            message: refused,
        });
    }
    match execute(&mut open, query_id, sql, guarded, plans, allowance, uplink).await {
        Ended::Gone => false,
        Ended::Reported => {
            let kept = report_context(&mut open, uplink).await;
            *slot = Slot::Open(Box::new(open));
            kept
        }
        Ended::Cancelled => {
            reconnect_after_cancel(slot, open, query_id, connect_timeout, uplink).await
        }
        // The client and its socket are dropped here: a client out of step with the server would
        // fail every later query. Closing the session also rolls back the backstop transaction. The
        // query that hit the loss is never sent again: whether it wrote is unknown.
        Ended::Lost => {
            slot.lose(open);
            true
        }
    }
}

/// Why an estimated plan of `sql` may not be asked for: the script changes
/// the plan request itself, so its batches run for real with nothing gating them. A script that does
/// not tokenize is refused with it, as the gate refuses it.
fn check_estimated_script(sql: &str) -> Result<(), String> {
    for token in tokenize(sql).map_err(|error| error.to_string())? {
        if !matches!(token.kind, TokenKind::Word | TokenKind::QuotedIdent) {
            continue;
        }
        let word = unquoted(token.text);
        if word.to_uppercase().starts_with(SHOWPLAN_WORD) {
            return Err(format!("an estimated plan may not change {word}"));
        }
    }
    Ok(())
}

/// A `[bracketed]` or `"quoted"` name without its quotes.
fn unquoted(name: &str) -> &str {
    name.trim_start_matches(['[', '"'])
        .trim_end_matches([']', '"'])
}

/// Switches the connection to another database, naming it the way the server does.
async fn use_database(
    connection: &mut Connection,
    database: &str,
    cancel: &AtomicBool,
) -> Result<(), QueryError> {
    let batch = format!("USE {}", quote_ident(database));
    drain(&mut connection.client, &batch, cancel).await
}

/// Reopens the connection a cancel dropped, with the settings kept on it, and `USE`s back into the
/// database the cancelled query ran in; false means the UI dropped its receiver. The cancelled query
/// is reported at once — the UI keeps the rows that came before the cancel, and a server that does
/// not answer cannot hold the cancel back — and what the UI is left with, a reopened connection or
/// none, goes into `slot`.
async fn reconnect_after_cancel(
    slot: &mut Slot,
    dropped: Connection,
    query_id: u64,
    connect_timeout: Duration,
    uplink: Uplink<'_>,
) -> bool {
    // Dropping the client of the cancelled connection, and with it its socket, is what stops the
    // query on the server; its settings and last known database are what the new one opens with.
    let Connection {
        config, context, ..
    } = dropped;
    let database = context.as_ref().map(|key| key.database.clone());

    if !uplink.send(Event::QueryFailed {
        query_id,
        message: CANCELLED.to_owned(),
    }) {
        return false;
    }
    uplink.cancel.store(false, Ordering::Relaxed);
    let reopened = reopen(config, database.as_deref(), connect_timeout, uplink.cancel).await;
    let Ok((mut reopened, _)) = reopened else {
        return uplink.send(Event::Disconnected);
    };
    // The UI already knows the database it was in: only a move is news to it.
    reopened.context = context;
    let kept = report_context(&mut reopened, uplink).await;
    *slot = Slot::Open(Box::new(reopened));
    kept
}

/// Re-reads the database of the connection and tells the UI when it moved; false means the UI
/// dropped its receiver. A context query that fails says nothing: the database the server last
/// named is still the one the queries ran in.
async fn report_context(connection: &mut Connection, uplink: Uplink<'_>) -> bool {
    let Ok(key) = context(&mut connection.client, uplink.cancel).await else {
        return true;
    };
    if connection.context.as_ref() == Some(&key) {
        return true;
    }
    connection.context = Some(key.clone());
    uplink.send(Event::ContextChanged(key))
}

/// The server and database this connection runs in, as the server names them.
async fn context(
    client: &mut Client<Compat<TcpStream>>,
    cancel: &AtomicBool,
) -> Result<DbKey, String> {
    let stream = wait_for(client.simple_query(CONTEXT_QUERY), cancel)
        .await
        .map_err(|error| error.to_string())?;
    let Some(row) = wait_for(stream.into_row(), cancel)
        .await
        .map_err(|error| error.to_string())?
    else {
        return Err("the context query returned no row".to_owned());
    };
    Ok(DbKey {
        server_name: text_of(&row, 0)?,
        database: text_of(&row, 1)?,
    })
}

/// Column `at` of `row` as the server wrote it; a NULL there is a server that does not answer for
/// itself, which is no key for history.
fn text_of(row: &Row, at: usize) -> Result<String, String> {
    row.try_get::<&str, _>(at)
        .map_err(|error| error.to_string())?
        .map(str::to_owned)
        .ok_or_else(|| format!("the context query returned no name for column {at}"))
}

/// What the UI is told about a connect the server never answered: host, port and seconds waited.
fn no_answer_text(cfg: &ConnConfig, waited: Duration) -> String {
    format!(
        "No answer from {}:{} within {} s",
        cfg.host,
        cfg.port,
        waited.as_secs()
    )
}

/// Opens one short-lived connection with these settings, within the connect budget, and returns the
/// server's version line; it runs nothing else and closes the connection again.
pub(crate) fn test_connect(cfg: &ConnConfig) -> Result<String, String> {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .map_err(|error| error.to_string())?;
    runtime.block_on(async {
        match timeout(CONNECT_TIMEOUT, connect(cfg)).await {
            Ok(Ok((_client, server))) => Ok(server),
            Ok(Err(error)) => Err(error.to_string()),
            Err(_) => Err(no_answer_text(cfg, CONNECT_TIMEOUT)),
        }
    })
}

/// Opens a connection with these settings and reads the server's version line from it.
pub(super) async fn connect(
    cfg: &ConnConfig,
) -> Result<(Client<Compat<TcpStream>>, String), ConnectError> {
    let config = cfg.to_tiberius();
    let tcp = TcpStream::connect(config.get_addr()).await?;
    tcp.set_nodelay(true)?;
    let mut client = Client::connect(config, tcp.compat_write()).await?;

    let Some(row) = client
        .simple_query("SELECT @@VERSION")
        .await?
        .into_row()
        .await?
    else {
        return Err(ConnectError::NoVersion);
    };
    let Ok(Some(version)) = row.try_get::<&str, _>(0) else {
        return Err(ConnectError::NoVersion);
    };
    Ok((client, version_line(version)))
}

/// The first line of `@@VERSION`: the version, without the build and copyright lines below it.
fn version_line(version: &str) -> String {
    version.lines().next().unwrap_or_default().to_owned()
}

/// Why a query stopped before its last batch; the message is what the UI shows.
#[derive(Debug, thiserror::Error)]
enum QueryError {
    #[error(transparent)]
    Driver(#[from] tiberius::error::Error),
    #[error("result too large")]
    TooLarge(#[from] CapacityError),
    /// Nothing is left to report to; the UI went away mid-query.
    #[error("the UI stopped listening")]
    Abandoned,
    /// The UI asked for this query to stop; its connection does not survive that.
    #[error("cancelled")]
    Cancelled,
}

/// What a query is asked to do with execution plans.
#[derive(Clone, Copy)]
enum Plans {
    /// A run: no plan is asked for.
    None,
    /// A run with `STATISTICS IO, TIME` on: the messages go to the Messages tab, no plan is collected.
    Statistics,
    /// The plan of a script the server compiles but never runs.
    Estimated,
    /// The plan of a run that really happens.
    Actual,
}

impl Plans {
    /// The batch that asks the server for these plans, and the batch that stops asking again.
    fn request(self) -> Option<(&'static str, &'static str)> {
        match self {
            Plans::None => None,
            Plans::Statistics => Some((STATISTICS_IO_TIME_ON, STATISTICS_IO_TIME_OFF)),
            Plans::Estimated => Some((SHOWPLAN_XML_ON, SHOWPLAN_XML_OFF)),
            Plans::Actual => Some((STATISTICS_XML_ON, STATISTICS_XML_OFF)),
        }
    }

    /// Whether the server runs the script: an estimated plan is only compiled.
    fn runs(self) -> bool {
        !matches!(self, Plans::Estimated)
    }

    /// Whether the plans the server reports are collected instead of streamed to the grid.
    fn collects(self) -> bool {
        matches!(self, Plans::Estimated | Plans::Actual)
    }
}

/// How a query ended, and what that means for the connection it ran on.
enum Ended {
    /// Its result is reported and the connection is still there.
    Reported,
    /// The UI cancelled it: the stream and the client are gone, so the connection has to reopen.
    Cancelled,
    /// Its failure is reported, and the socket broke or the server's answer could not be read: the
    /// client is out of step with the server and has to go.
    Lost,
    /// The UI went away; the DB thread ends.
    Gone,
}

/// Waits for `work`, looking at `cancel` every [`CANCEL_POLL`] that it takes and on every answer it
/// brings; the driver errors of `work` come back as they are. A stream of rows faster than
/// [`CANCEL_POLL`] never lets a wait time out, so the flag is read on the answers too. The future is
/// re-polled, never restarted, so a server that stays silent is never asked the same thing twice —
/// only the wait around it is restarted.
async fn wait_for<T>(
    work: impl Future<Output = Result<T, tiberius::error::Error>>,
    cancel: &AtomicBool,
) -> Result<T, QueryError> {
    tokio::pin!(work);
    loop {
        match timeout(CANCEL_POLL, &mut work).await {
            Ok(Ok(_)) if cancel.load(Ordering::Relaxed) => return Err(QueryError::Cancelled),
            Ok(Ok(value)) => return Ok(value),
            Ok(Err(error)) => return Err(error.into()),
            Err(_) if cancel.load(Ordering::Relaxed) => return Err(QueryError::Cancelled),
            Err(_) => {}
        }
    }
}

/// Waits for `work`, looking at `cancel` every [`CANCEL_POLL`]; `None` means the flag was set first
/// and `work` is dropped. The future is re-polled, never restarted.
async fn cancellable<T>(work: impl Future<Output = T>, cancel: &AtomicBool) -> Option<T> {
    tokio::pin!(work);
    loop {
        match timeout(CANCEL_POLL, &mut work).await {
            Ok(value) => return Some(value),
            Err(_) if cancel.load(Ordering::Relaxed) => return None,
            Err(_) => {}
        }
    }
}

/// Runs every batch of one script on an open connection, streaming its result sets as they arrive
/// and collecting the plans the server reports for it. While `guarded`, the batches run inside the
/// backstop transaction, which is closed again before the query is reported, so a write the gate
/// missed is undone whatever the UI is told about it; the single-use override runs the same script
/// with `guarded` off. A set cancel flag ends the query and costs the connection; the rows of all
/// its batches together pause at `allowance`.
async fn execute(
    connection: &mut Connection,
    query_id: u64,
    sql: String,
    guarded: bool,
    plans: Plans,
    allowance: &AtomicU64,
    uplink: Uplink<'_>,
) -> Ended {
    let started = Instant::now();
    let mut progress = Progress {
        set_index: 0,
        rows: 0,
        allowance,
    };
    let mut collected = Collected::default();
    let mut failed: Option<String> = None;
    let mut cancelled = false;
    let mut lost = false;

    if guarded {
        match drain(&mut connection.client, BEGIN_TRANSACTION, uplink.cancel).await {
            Ok(()) => {}
            Err(QueryError::Cancelled) => cancelled = true,
            Err(error) => {
                lost = loses_connection(&error);
                failed = Some(error.to_string());
            }
        }
    }

    // The plan request goes out as a batch of its own: the server answers it in the batch it is
    // written in, so it cannot share one with the statements it plans. A script whose request failed
    // never goes out: an estimated plan that could not be asked for must not run the script instead.
    let request = plans.request();
    let mut asked = false;
    if failed.is_none()
        && !cancelled
        && let Some((on, _)) = request
    {
        match drain(&mut connection.client, on, uplink.cancel).await {
            Ok(()) => asked = true,
            Err(QueryError::Cancelled) => cancelled = true,
            Err(error) => {
                lost = loses_connection(&error);
                failed = Some(error.to_string());
            }
        }
    }

    if failed.is_none() && !cancelled {
        for batch in split_batches(&sql) {
            match run_batch(
                &mut connection.client,
                &batch,
                query_id,
                &mut progress,
                &mut collected,
                plans,
                uplink,
            )
            .await
            {
                Ok(()) => {}
                Err(QueryError::Abandoned) => return Ended::Gone,
                Err(QueryError::Cancelled) => {
                    cancelled = true;
                    break;
                }
                Err(error) if loses_connection(&error) => {
                    lost = true;
                    failed = Some(error.to_string());
                    break;
                }
                Err(e) => {
                    failed = Some(e.to_string());
                    break;
                }
            }
        }
    }

    // The plan request is undone before anything else the query still owes it: with SHOWPLAN_XML on,
    // the server answers a batch with a plan instead of running it, so a rollback that came first
    // would never roll back. Also after a batch that failed, and after a script that never ran
    // because its plan request or its transaction failed to open. A cancelled query is not asked to
    // undo it, nor is a query whose connection is lost: its connection, and with it its settings,
    // is already on its way out.
    if !cancelled
        && !lost
        && asked
        && let Some((_, off)) = request
    {
        match drain(&mut connection.client, off, uplink.cancel).await {
            Ok(()) => {}
            Err(QueryError::Cancelled) => cancelled = true,
            Err(error) => {
                lost = loses_connection(&error);
                failed = Some(match failed {
                    Some(message) => {
                        format!("{message}; the plan request could not be turned off: {error}")
                    }
                    None => error.to_string(),
                });
            }
        }
    }

    // Also after a batch that failed with the transaction still open, and after a batch that never
    // ran because opening it failed. A rollback that itself failed says the session may still hold
    // an open transaction, so it is told whatever else already went wrong. A cancelled query is not
    // asked to roll back, nor is a query whose connection is lost: its connection is already on its
    // way out.
    if !cancelled && !lost && guarded {
        match drain(&mut connection.client, ROLLBACK_TRANSACTION, uplink.cancel).await {
            Ok(()) => {}
            Err(QueryError::Cancelled) => cancelled = true,
            Err(error) => {
                lost = loses_connection(&error);
                failed = Some(match failed {
                    Some(message) => format!("{message}; the rollback failed too: {error}"),
                    None => error.to_string(),
                });
            }
        }
    }

    if cancelled {
        return Ended::Cancelled;
    }
    // The plans go out before the query is reported, and a query that failed still sends the plans
    // of the batches that did come back: they are what the user asked for, and the failure of one
    // batch says nothing about the plan of the one before it. A script whose batches report no plan
    // at all — only DECLARE and SET — sends no Plan event, only its end event.
    let Collected { xml, messages, .. } = collected;
    if !xml.is_empty() && !uplink.send(Event::Plan { query_id, xml }) {
        return Ended::Gone;
    }
    if !messages.is_empty()
        && !uplink.send(Event::Messages {
            query_id,
            lines: messages,
        })
    {
        return Ended::Gone;
    }
    let ended = match failed {
        Some(message) if lost => Event::QueryFailed {
            query_id,
            message: format!("{message}; {LOST}"),
        },
        Some(message) => Event::QueryFailed { query_id, message },
        None => Event::QueryDone {
            query_id,
            elapsed: started.elapsed(),
            total_rows: progress.rows,
        },
    };
    if !uplink.send(ended) {
        Ended::Gone
    } else if lost {
        Ended::Lost
    } else {
        Ended::Reported
    }
}

/// Whether a driver error leaves the client out of step with the server: the socket broke, or the
/// server's answer could not be read. A server error, such as a failed statement, leaves it in step.
fn loses_connection(error: &QueryError) -> bool {
    matches!(
        error,
        QueryError::Driver(
            tiberius::error::Error::Io { .. }
                | tiberius::error::Error::Protocol(_)
                | tiberius::error::Error::Tls(_)
        )
    )
}

/// Runs a batch whose result the UI never sees, reading its stream to the end so the next query can
/// be sent on the same connection; a set `cancel` ends the wait.
async fn drain(
    client: &mut Client<Compat<TcpStream>>,
    batch: &str,
    cancel: &AtomicBool,
) -> Result<(), QueryError> {
    let mut stream = wait_for(client.simple_query(batch), cancel).await?;
    while wait_for(stream.try_next(), cancel).await?.is_some() {}
    Ok(())
}

/// What a query gathers besides its rows: the showplan documents and the server's info messages.
#[derive(Default)]
struct Collected {
    xml: Vec<String>,
    messages: Vec<String>,
    bytes: usize,
}

impl Collected {
    /// Keeps one info message, up to `MESSAGES_LIMIT` bytes in all.
    fn push_message(&mut self, text: &str) {
        if self.bytes + text.len() <= MESSAGES_LIMIT {
            self.bytes += text.len();
            self.messages.push(text.to_owned());
        }
    }
}

/// The most bytes of info messages one query keeps.
const MESSAGES_LIMIT: usize = 1 << 20;

/// Streams one batch to the UI: what the server announces opens a set, its rows go out in chunks,
/// and a set ends with its batch — the last chunk goes out even when the batch fails, and even when
/// a cancel interrupts it. `progress` numbers the sets and counts the rows across all batches, and a
/// row past its allowance waits in [`paused`] until the UI raises the allowance or cancels. For a
/// query that asked for plans, a set the server sent a plan in is the exception: its XML is
/// collected in `xml` for the `Plan` event, costing the query neither a set number nor a row.
async fn run_batch(
    client: &mut Client<Compat<TcpStream>>,
    batch: &str,
    query_id: u64,
    progress: &mut Progress<'_>,
    collected: &mut Collected,
    plans: Plans,
    uplink: Uplink<'_>,
) -> Result<(), QueryError> {
    let mut stream = wait_for(client.simple_query(batch), uplink.cancel).await?;
    let mut open: Option<(usize, Batcher)> = None;
    let mut plan_set = false;

    let emit = |event| {
        if uplink.send(event) {
            Ok(())
        } else {
            Err(QueryError::Abandoned)
        }
    };
    // What the open set still holds goes out under the index it was announced with.
    let flush = |set: &mut Option<(usize, Batcher)>| -> Result<(), QueryError> {
        let Some((index, chunk)) = set
            .as_mut()
            .and_then(|(index, batcher)| batcher.flush().map(|chunk| (*index, chunk)))
        else {
            return Ok(());
        };
        emit(Event::Rows {
            query_id,
            set_index: index,
            rows: chunk,
        })
    };

    // Streaming in a block of its own: however it ends — stream end, server error, an oversized
    // result, a cancel — the flush below still ships what the open set holds.
    let streamed: Result<(), QueryError> = async {
        while let Some(item) = wait_for(stream.try_next(), uplink.cancel).await? {
            match item {
                QueryItem::Metadata(meta) => {
                    flush(&mut open)?;
                    let columns = columns_of(meta.columns());
                    if plans.collects() && is_plan_set(&columns) {
                        // A plan is no result set: nothing is announced for it and no set is opened.
                        plan_set = true;
                    } else {
                        plan_set = false;
                        emit(Event::ResultStarted {
                            query_id,
                            set_index: progress.set_index,
                            columns: columns.clone(),
                        })?;
                        open = Some((
                            progress.set_index,
                            Batcher::new(columns, CHUNK_ROWS, CHUNK_AGE),
                        ));
                        progress.set_index += 1;
                    }
                }
                QueryItem::Row(row) if plan_set => {
                    // One cell, holding the whole showplan XML document of one statement.
                    let mut text = String::new();
                    for (_, data) in row.cells() {
                        write_cell(data, &mut text);
                    }
                    collected.xml.push(text);
                }
                QueryItem::Row(row) => {
                    // The server always announces a set before its rows, so a row without one is a
                    // protocol break the driver reports as an error of its own.
                    if open.is_none() {
                        continue;
                    }
                    // Checked on the next row, not after the last allowed one: a result of exactly
                    // the allowance ends without a pause.
                    if progress.rows >= progress.allowance.load(Ordering::Relaxed) {
                        flush(&mut open)?;
                        emit(Event::Paused {
                            query_id,
                            rows: progress.rows,
                        })?;
                        paused(progress, uplink.cancel).await?;
                    }
                    let Some((index, batcher)) = open.as_mut() else {
                        continue;
                    };
                    for (_, data) in row.cells() {
                        batcher.current().push_cell(|text| write_cell(data, text))?;
                    }
                    progress.rows += 1;
                    if let Some(chunk) = batcher.row_done(Instant::now()) {
                        emit(Event::Rows {
                            query_id,
                            set_index: *index,
                            rows: chunk,
                        })?;
                    }
                }
                QueryItem::Info(info) => {
                    // Rows the batcher holds were sent before this message: they go out first.
                    flush(&mut open)?;
                    collected.push_message(info.message());
                    emit(Event::Info {
                        query_id,
                        message: info.message().to_owned(),
                    })?;
                }
                QueryItem::RowCount(rows) => {
                    flush(&mut open)?;
                    emit(Event::StatementDone { query_id, rows })?;
                }
                // The stream still ends with the first error, which fails the query.
                QueryItem::Error(error) => {
                    flush(&mut open)?;
                    emit(Event::BatchError {
                        query_id,
                        message: tiberius::error::Error::Server(error).to_string(),
                    })?;
                }
            }
        }
        Ok(())
    }
    .await;

    // A set ends with its batch: its last chunk goes out now, not when a later batch reports.
    flush(&mut open)?;
    streamed
}

/// Where a query is across its batches: the index the next set is announced under, the rows read
/// so far, and the rows the UI allows it before it pauses.
struct Progress<'a> {
    set_index: usize,
    rows: u64,
    allowance: &'a AtomicU64,
}

/// Holds a query at its allowance, reading nothing so the server waits on the socket, until the UI
/// raises the allowance past the rows read or cancels the query.
async fn paused(progress: &Progress<'_>, cancel: &AtomicBool) -> Result<(), QueryError> {
    loop {
        if cancel.load(Ordering::Relaxed) {
            return Err(QueryError::Cancelled);
        }
        if progress.allowance.load(Ordering::Relaxed) > progress.rows {
            return Ok(());
        }
        tokio::time::sleep(CANCEL_POLL).await;
    }
}

/// The T-SQL name of a column type, the vocabulary `value_kind` and the filter builder key on.
fn sql_type_name(ty: ColumnType) -> &'static str {
    match ty {
        ColumnType::Int1 => "tinyint",
        ColumnType::Int2 => "smallint",
        ColumnType::Int4 | ColumnType::Intn => "int",
        ColumnType::Int8 => "bigint",
        ColumnType::Bit | ColumnType::Bitn => "bit",
        ColumnType::Float4 => "real",
        ColumnType::Float8 | ColumnType::Floatn => "float",
        ColumnType::Money => "money",
        ColumnType::Money4 => "smallmoney",
        ColumnType::Decimaln => "decimal",
        ColumnType::Numericn => "numeric",
        ColumnType::Datetime | ColumnType::Datetimen => "datetime",
        ColumnType::Datetime4 => "smalldatetime",
        ColumnType::Daten => "date",
        ColumnType::Timen => "time",
        ColumnType::Datetime2 => "datetime2",
        ColumnType::DatetimeOffsetn => "datetimeoffset",
        ColumnType::Guid => "uniqueidentifier",
        ColumnType::BigVarChar => "varchar",
        ColumnType::BigChar => "char",
        ColumnType::Text => "text",
        ColumnType::NVarchar => "nvarchar",
        ColumnType::NChar => "nchar",
        ColumnType::NText => "ntext",
        ColumnType::BigVarBin => "varbinary",
        ColumnType::BigBinary => "binary",
        ColumnType::Image => "image",
        ColumnType::Xml => "xml",
        ColumnType::Udt => "udt",
        ColumnType::SSVariant => "sql_variant",
        ColumnType::Null => "null",
    }
}

/// The columns of a result set as the UI sees them.
fn columns_of(columns: &[Column]) -> Vec<ColumnMeta> {
    columns
        .iter()
        .map(|column| ColumnMeta {
            name: column.name().to_owned(),
            type_name: sql_type_name(column.column_type()).to_owned(),
        })
        .collect()
}

/// The set the server sent a plan in: one column, named for the showplan XML it carries. That name
/// is what tells a plan apart from the result sets of a script that asked for statistics itself.
fn is_plan_set(columns: &[ColumnMeta]) -> bool {
    columns.len() == 1 && columns[0].name == SHOWPLAN_COLUMN
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::catalog::Node;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::mpsc::RecvTimeoutError;

    /// How long the DB thread may take to answer a command that needs no server.
    const ANSWER_WITHIN: Duration = Duration::from_secs(5);

    // A type name the filter builder or sort does not know turns a number column into text: every
    // driver type must name a T-SQL type, and the plain value types one `value_kind` classifies.
    #[test]
    fn every_driver_type_names_a_sql_type_the_value_kind_knows() {
        use crate::model::sort::{ValueKind, value_kind};
        let opaque = [
            ColumnType::Udt,
            ColumnType::Null,
            ColumnType::SSVariant,
            ColumnType::BigVarBin,
            ColumnType::BigBinary,
            ColumnType::Image,
            ColumnType::Guid,
        ];
        let all = [
            (ColumnType::Int1, "tinyint"),
            (ColumnType::Int2, "smallint"),
            (ColumnType::Int4, "int"),
            (ColumnType::Int8, "bigint"),
            (ColumnType::Intn, "int"),
            (ColumnType::Bit, "bit"),
            (ColumnType::Bitn, "bit"),
            (ColumnType::Float4, "real"),
            (ColumnType::Float8, "float"),
            (ColumnType::Floatn, "float"),
            (ColumnType::Money, "money"),
            (ColumnType::Money4, "smallmoney"),
            (ColumnType::Decimaln, "decimal"),
            (ColumnType::Numericn, "numeric"),
            (ColumnType::Datetime, "datetime"),
            (ColumnType::Datetimen, "datetime"),
            (ColumnType::Datetime4, "smalldatetime"),
            (ColumnType::Daten, "date"),
            (ColumnType::Timen, "time"),
            (ColumnType::Datetime2, "datetime2"),
            (ColumnType::DatetimeOffsetn, "datetimeoffset"),
            (ColumnType::Guid, "uniqueidentifier"),
            (ColumnType::BigVarChar, "varchar"),
            (ColumnType::BigChar, "char"),
            (ColumnType::Text, "text"),
            (ColumnType::NVarchar, "nvarchar"),
            (ColumnType::NChar, "nchar"),
            (ColumnType::NText, "ntext"),
            (ColumnType::BigVarBin, "varbinary"),
            (ColumnType::BigBinary, "binary"),
            (ColumnType::Image, "image"),
            (ColumnType::Xml, "xml"),
            (ColumnType::Udt, "udt"),
            (ColumnType::SSVariant, "sql_variant"),
            (ColumnType::Null, "null"),
        ];
        for (ty, name) in all {
            assert_eq!(sql_type_name(ty), name, "{ty:?}");
            if !opaque.contains(&ty) {
                assert_ne!(value_kind(name), ValueKind::Other, "{ty:?} -> {name}");
            }
        }
    }

    fn config_to(port: u16) -> ConnConfig {
        ConnConfig {
            host: "127.0.0.1".to_owned(),
            port,
            user: "sa".to_owned(),
            password: "pw".to_owned(),
            ..ConnConfig::default()
        }
    }

    // A refused TCP connection has to reach the UI as a worded ConnectFailed, not be swallowed.
    #[test]
    fn connect_to_a_closed_port_reports_connect_failed() {
        let worker = spawn(|| {});
        worker
            .commands
            .send(Command::Connect(config_to(1)))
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
            .send(Command::Execute {
                query_id: 7,
                sql: "SELECT 1".to_owned(),
                allow_write: false,
                statistics: false,
            })
            .unwrap();

        let event = worker.events.recv_timeout(ANSWER_WITHIN).unwrap();
        assert!(
            matches!(event, Event::QueryFailed { query_id: 7, message } if message == "not connected")
        );
    }

    // A cancel flag the UI set too early, or for a query that ended without looking at it, would
    // otherwise cancel the next query before its first row is asked for.
    #[test]
    fn execute_clears_the_cancel_flag_before_it_starts() {
        let worker = spawn(|| {});
        worker.cancel.store(true, Ordering::Relaxed);
        worker
            .commands
            .send(Command::Execute {
                query_id: 1,
                sql: "SELECT 1".to_owned(),
                allow_write: false,
                statistics: false,
            })
            .unwrap();

        assert!(matches!(
            worker.events.recv_timeout(ANSWER_WITHIN).unwrap(),
            Event::QueryFailed { query_id: 1, .. }
        ));
        assert!(!worker.cancel.load(Ordering::Relaxed));
    }

    // The explorer matches the answer to the node it drew and shows its failure there; without a
    // connection there is nothing to list, and the node still has to come back in the event.
    #[test]
    fn explore_without_a_connection_names_the_node_it_could_not_list() {
        let worker = spawn(|| {});
        worker
            .commands
            .send(Command::Explore {
                request_id: 4,
                node: Node::Databases,
            })
            .unwrap();

        let event = worker.events.recv_timeout(ANSWER_WITHIN).unwrap();
        assert!(
            matches!(event, Event::ExploreFailed { request_id: 4, node: Node::Databases, message }
                if message == "not connected")
        );
    }

    // The UI answers a failed database switch by name; without a connection there is no session to
    // switch, and the database it asked for still has to come back in the event.
    #[test]
    fn use_database_without_a_connection_names_the_database_it_could_not_switch() {
        let worker = spawn(|| {});
        worker
            .commands
            .send(Command::UseDatabase("tempdb".to_owned()))
            .unwrap();

        let event = worker.events.recv_timeout(ANSWER_WITHIN).unwrap();
        assert!(matches!(event, Event::UseFailed { database, message }
                if database == "tempdb" && message == "not connected"));
    }

    // The plan pane waits for an answer under the query_id it sent: without a connection there is no
    // session to plan on, and the query it asked about still has to come back in the event.
    #[test]
    fn explain_without_a_connection_answers_its_own_query() {
        let worker = spawn(|| {});
        worker
            .commands
            .send(Command::Explain {
                query_id: 9,
                sql: "SELECT 1".to_owned(),
                actual: false,
            })
            .unwrap();

        let event = worker.events.recv_timeout(ANSWER_WITHIN).unwrap();
        assert!(
            matches!(event, Event::QueryFailed { query_id: 9, message } if message == "not connected")
        );
    }

    // The estimated path skips the read-only gate because nothing runs: a script that changes the
    // plan request itself runs anyway, and a script that cannot be tokenized cannot be judged.
    #[test]
    fn an_estimated_script_that_changes_showplan_is_refused() {
        for script in [
            "SET SHOWPLAN_XML OFF\nGO\nKILL 53",
            "set showplan_all on",
            "SELECT [SHOWPLAN_XML] FROM t",
            "SELECT 'unterminated",
        ] {
            assert!(
                check_estimated_script(script).is_err(),
                "{script} would run for real on the ungated estimated path"
            );
        }
        for script in ["UPDATE orders SET total = 2", "SELECT * FROM plan_cache"] {
            assert!(
                check_estimated_script(script).is_ok(),
                "{script} runs nothing, so its plan is asked for as usual"
            );
        }
    }

    // The definition pane matches its answer to the request_id it sent: without a connection there is
    // no source to read, and the pane still has to be told why it stays empty.
    #[test]
    fn definition_without_a_connection_answers_its_own_request() {
        let worker = spawn(|| {});
        worker
            .commands
            .send(Command::Definition {
                request_id: 5,
                database: "tempdb".to_owned(),
                schema: "dbo".to_owned(),
                object: "orders".to_owned(),
            })
            .unwrap();

        let event = worker.events.recv_timeout(ANSWER_WITHIN).unwrap();
        assert!(
            matches!(event, Event::DefinitionFailed { request_id: 5, message }
                if message == "not connected")
        );
    }

    // A health pill waiting for an answer that never comes stays grey without a reason: without a
    // connection the request has to be answered with a failure.
    #[test]
    fn health_without_a_connection_says_not_connected() {
        let worker = spawn(|| {});
        worker.commands.send(Command::Health).unwrap();

        let event = worker.events.recv_timeout(ANSWER_WITHIN).unwrap();
        assert!(matches!(event, Event::HealthFailed(message) if message == "not connected"));
    }

    // Completion and quick search wait for a catalog that never arrives: a load that cannot be read
    // has no event of its own to fail with, so the database it could not read has to reach the UI.
    #[test]
    fn load_catalog_without_a_connection_names_the_database_it_could_not_read() {
        let worker = spawn(|| {});
        worker
            .commands
            .send(Command::LoadCatalog {
                database: "tempdb".to_owned(),
            })
            .unwrap();

        let event = worker.events.recv_timeout(ANSWER_WITHIN).unwrap();
        assert!(matches!(event, Event::UseFailed { database, message }
                if database == "tempdb" && message == "not connected"));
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
            Command::Execute {
                query_id: 1,
                sql: String::new(),
                allow_write: false,
                statistics: false,
            },
            Command::LoadCatalog {
                database: "tempdb".to_owned(),
            },
            Command::Disconnect,
        ] {
            worker.commands.send(cmd).unwrap();
        }
        worker.commands.send(Command::Shutdown).unwrap();
        drop(worker.commands);

        let mut events = Vec::new();
        while let Ok(event) = worker.events.recv() {
            events.push(event);
        }
        assert_eq!(events.len(), 3);
        assert!(matches!(events[0], Event::QueryFailed { query_id: 1, .. }));
        assert!(matches!(events[1], Event::UseFailed { .. }));
        assert!(matches!(events[2], Event::Disconnected));
        assert_eq!(notified.load(Ordering::Relaxed), 3);
    }

    // A server that takes the socket and never answers has to end in "No answer from": without the
    // timeout the worker hangs and every later command queues behind it.
    #[test]
    fn a_silent_server_times_out_the_connect() {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let worker = spawn_with_connect_timeout(|| {}, Duration::from_millis(200));
        worker
            .commands
            .send(Command::Connect(config_to(port)))
            .unwrap();

        let event = worker.events.recv_timeout(ANSWER_WITHIN).unwrap();
        assert!(
            matches!(&event, Event::ConnectFailed { message } if *message == format!("No answer from 127.0.0.1:{port} within 0 s")),
            "a silent server has to hit the timeout, not an early error"
        );
    }

    // The status bar shows the version only: @@VERSION carries build and copyright lines below it.
    #[test]
    fn version_line_keeps_the_first_line_of_the_server_value() {
        let value = "Microsoft SQL Server 2022 (RTM-CU16) (KB5017553) - 16.0.4125.3 (X64)\n\
                     \tJun  1 2023 09:51:58\n\
                     \tCopyright (C) 2022 Microsoft Corporation\n\
                     \tDeveloper Edition (64-bit) on Windows 10 Pro 10.0 <X64>";
        assert_eq!(
            version_line(value),
            "Microsoft SQL Server 2022 (RTM-CU16) (KB5017553) - 16.0.4125.3 (X64)"
        );
        assert_eq!(version_line(""), "");
    }

    // Shutdown has to leave the loop, or the thread and its connection outlive the window.
    #[test]
    fn shutdown_ends_the_thread() {
        let worker = spawn(|| {});
        worker.commands.send(Command::Shutdown).unwrap();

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

    // The card fixes the words for a result set that outgrows the arena; the conversion going to
    // another variant, or the text changing, is what this catches.
    #[test]
    fn an_overlarge_result_says_result_too_large() {
        assert_eq!(
            QueryError::from(CapacityError).to_string(),
            "result too large"
        );
    }

    // A broken socket or an unreadable answer kept as "in step" leaves a dead client in its slot; a
    // value the driver could not convert counted as lost drops a healthy connection. A server error
    // cannot be built outside tiberius: the live tests that run on after a failed batch pin it.
    #[test]
    fn only_a_broken_socket_or_answer_loses_the_connection() {
        use tiberius::error::Error;
        for lost in [
            Error::Io {
                kind: std::io::ErrorKind::UnexpectedEof,
                message: "eof".to_owned(),
            },
            Error::Protocol("header: invalid packet type: 255".into()),
            Error::Tls("handshake".to_owned()),
        ] {
            let text = lost.to_string();
            assert!(loses_connection(&QueryError::Driver(lost)), "{text}");
        }
        for kept in [
            Error::Conversion("not an int".into()),
            Error::Encoding("unknown collation".into()),
            Error::Utf16,
        ] {
            let text = kept.to_string();
            assert!(!loses_connection(&QueryError::Driver(kept)), "{text}");
        }
    }

    // A wait that only watches for its work to finish hangs on a server that never answers: a set
    // flag has to end a wait on work that is never ready.
    #[test]
    fn a_set_cancel_flag_ends_a_wait_on_work_that_never_finishes() {
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_time()
            .build()
            .unwrap();
        let cancel = AtomicBool::new(true);
        let ended = runtime.block_on(cancellable(std::future::pending::<()>(), &cancel));
        assert!(ended.is_none());
    }

    // A wait that lets work through whatever the flag says drops cancels on fast servers; a wait
    // that always cancels fails every read.
    #[test]
    fn a_wait_ends_on_the_flag_and_otherwise_returns_the_answer() {
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_time()
            .build()
            .unwrap();
        let answer = || std::future::ready(Ok::<_, tiberius::error::Error>(5));
        let idle = AtomicBool::new(false);
        assert_eq!(
            runtime.block_on(cancellable(std::future::ready(5), &idle)),
            Some(5)
        );
        assert!(matches!(runtime.block_on(wait_for(answer(), &idle)), Ok(5)));
        let set = AtomicBool::new(true);
        assert!(matches!(
            runtime.block_on(wait_for(answer(), &set)),
            Err(QueryError::Cancelled)
        ));
    }

    // A flipped bound or a missing byte count lets a chatty query grow the messages without limit,
    // or drops a message that still fits: up to the limit exactly is kept, past it is dropped, and
    // a later message that fits again is kept.
    #[test]
    fn info_messages_stop_at_the_byte_limit() {
        let mut collected = Collected::default();
        let head = "x".repeat(MESSAGES_LIMIT - 10);
        collected.push_message(&head);
        collected.push_message("eleven char");
        collected.push_message("ten chars!");
        collected.push_message("y");
        assert_eq!(collected.messages, vec![head, "ten chars!".to_owned()]);
    }
}
