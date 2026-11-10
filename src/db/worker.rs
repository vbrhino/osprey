//! The DB thread: connecting, enforcing read-only, running batches, streaming rows, stopping a
//! query the UI cancels, listing the catalog, reporting which database the connection is in.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, Sender};
use std::time::{Duration, Instant};

use futures_util::TryStreamExt;
use tiberius::{Client, Column, QueryItem, Row};
use tokio::net::TcpStream;
use tokio::time::timeout;
use tokio_util::compat::{Compat, TokioAsyncWriteCompatExt};

use crate::conn::config::{ConnConfig, DbKey};
use crate::db::catalog::{self, quote_ident};
use crate::db::protocol::{Batcher, Command, Event};
use crate::model::cell::write_cell;
use crate::model::result::{CapacityError, ColumnMeta};
use crate::sql::batch::split_batches;
use crate::sql::readonly::check_read_only;

/// How long one connect attempt may take before the UI is told it timed out.
const CONNECT_TIMEOUT: Duration = Duration::from_secs(10);
/// How long a wait for the server may go by between two looks at the cancel flag.
const CANCEL_POLL: Duration = Duration::from_millis(50);
/// What the UI is told about a query it cancelled itself.
const CANCELLED: &str = "cancelled";
/// Opens the backstop transaction a read-only connection runs its batches in.
const BEGIN_TRANSACTION: &str = "BEGIN TRANSACTION";
/// Closes that transaction again, undoing whatever the batches did to it.
const ROLLBACK_TRANSACTION: &str = "IF @@TRANCOUNT > 0 ROLLBACK TRANSACTION";
/// The server and database the connection runs in, as the server itself names them.
const CONTEXT_QUERY: &str = "SELECT CAST(SERVERPROPERTY('ServerName') AS nvarchar(128)), DB_NAME()";
/// Rows one `Rows` event carries at most.
const CHUNK_ROWS: usize = 2_000;
/// How long a chunk of fewer than [`CHUNK_ROWS`] rows may wait for more of them.
const CHUNK_AGE: Duration = Duration::from_millis(50);

/// The channels to the DB thread; dropping `commands` ends it, dropping `events` at its next event.
pub struct WorkerHandle {
    /// Send requests to the DB thread here.
    pub commands: Sender<Command>,
    /// Read what happened on the DB thread from here.
    pub events: Receiver<Event>,
    /// Set by the UI to ask the DB thread to cancel the query it is running.
    pub cancel: Arc<AtomicBool>,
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
    std::thread::spawn(move || run(cmd_rx, evt_tx, cancel, notify, connect_timeout));
    WorkerHandle {
        commands,
        events,
        cancel: handle_cancel,
    }
}

/// Why a connect attempt failed; the message is what the UI shows the user.
#[derive(Debug, thiserror::Error)]
enum ConnectError {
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
            send(
                &evt_tx,
                &notify,
                Event::ConnectFailed {
                    message: e.to_string(),
                },
            );
            return;
        }
    };

    let mut connection = None;
    while let Ok(cmd) = cmd_rx.recv() {
        if !runtime.block_on(handle(
            cmd,
            &mut connection,
            &cancel,
            &evt_tx,
            &notify,
            connect_timeout,
        )) {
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
}

/// Handles one command; false means the UI dropped its receiver and the thread should end.
async fn handle(
    cmd: Command,
    connection: &mut Option<Connection>,
    cancel: &AtomicBool,
    events: &Sender<Event>,
    notify: &dyn Fn(),
    connect_timeout: Duration,
) -> bool {
    match cmd {
        // A connect replaces the connection it follows, so a failed one leaves nothing behind that
        // the UI, which was told it failed, could still run a query on.
        Command::Connect(cfg) => {
            *connection = None;
            match timeout(connect_timeout, connect(&cfg)).await {
                Ok(Ok((client, server))) => {
                    if !send(events, notify, Event::Connected { server }) {
                        return false;
                    }
                    let mut opened = Connection {
                        client,
                        config: cfg,
                        context: None,
                    };
                    let kept = report_context(&mut opened, events, notify).await;
                    *connection = Some(opened);
                    kept
                }
                Ok(Err(e)) => send(
                    events,
                    notify,
                    Event::ConnectFailed {
                        message: e.to_string(),
                    },
                ),
                Err(_) => send(
                    events,
                    notify,
                    Event::ConnectFailed {
                        message: "connect timeout".to_owned(),
                    },
                ),
            }
        }
        Command::Execute {
            query_id,
            sql,
            allow_write,
        } => {
            // A flag set for a query that already ended, or for none at all, may not eat this one.
            cancel.store(false, Ordering::Relaxed);
            // The connection is held out of its slot for the length of its query: a cancel hands it
            // to the reconnect, which may leave the UI without one.
            let Some(mut open) = connection.take() else {
                return send(
                    events,
                    notify,
                    Event::QueryFailed {
                        query_id,
                        message: "not connected".to_owned(),
                    },
                );
            };
            // The single-use override: for this command alone the gate and the backstop transaction
            // stay closed, whatever the connection itself allows.
            let guarded = open.config.read_only && !allow_write;
            // Refused before a single byte of the script goes out: a batch that ran already
            // wrote.
            if guarded && let Err(refused) = check_read_only(&sql) {
                *connection = Some(open);
                return send(
                    events,
                    notify,
                    Event::QueryFailed {
                        query_id,
                        message: refused.to_string(),
                    },
                );
            }
            match execute(&mut open, query_id, sql, guarded, cancel, events, notify).await {
                Ended::Gone => false,
                Ended::Reported => {
                    let kept = report_context(&mut open, events, notify).await;
                    *connection = Some(open);
                    kept
                }
                Ended::Cancelled => {
                    reconnect_after_cancel(
                        connection,
                        open,
                        query_id,
                        connect_timeout,
                        events,
                        notify,
                    )
                    .await
                }
            }
        }
        // No context query after it: the explorer reads databases other than the current one, and
        // the UI would reload its history and favorites over a database nothing moved to.
        Command::Explore { request_id, node } => match connection.as_mut() {
            None => send(
                events,
                notify,
                Event::ExploreFailed {
                    request_id,
                    node,
                    message: "not connected".to_owned(),
                },
            ),
            Some(connection) => {
                let answer = match catalog::children(&mut connection.client, &node).await {
                    Ok(items) => Event::Explored {
                        request_id,
                        node,
                        items,
                    },
                    Err(message) => Event::ExploreFailed {
                        request_id,
                        node,
                        message,
                    },
                };
                send(events, notify, answer)
            }
        },
        Command::UseDatabase(database) => match connection.as_mut() {
            None => send(
                events,
                notify,
                Event::UseFailed {
                    database,
                    message: "not connected".to_owned(),
                },
            ),
            Some(connection) => {
                if let Err(message) = use_database(connection, &database).await {
                    return send(events, notify, Event::UseFailed { database, message });
                }
                report_context(connection, events, notify).await
            }
        },
        // Placeholder until the plans card: the shape is fixed so the UI can send it.
        Command::Explain { query_id, .. } => send(
            events,
            notify,
            Event::QueryFailed {
                query_id,
                message: "not implemented".to_owned(),
            },
        ),
        // Placeholder until the definitions card.
        Command::Definition { request_id, .. } => send(
            events,
            notify,
            Event::DefinitionFailed {
                request_id,
                message: "not implemented".to_owned(),
            },
        ),
        // Placeholder until the completion catalog card: a catalog has no answer to give back yet.
        Command::LoadCatalog { .. } => true,
        Command::Disconnect => {
            *connection = None;
            send(events, notify, Event::Disconnected)
        }
        Command::Shutdown => false,
    }
}

/// Switches the connection to another database, naming it the way the server does.
async fn use_database(connection: &mut Connection, database: &str) -> Result<(), String> {
    let batch = format!("USE {}", quote_ident(database));
    drain(&mut connection.client, &batch)
        .await
        .map_err(|error| error.to_string())
}

/// Reopens the connection a cancel dropped, with the settings kept on it, and `USE`s back into the
/// database the cancelled query ran in; false means the UI dropped its receiver. The cancelled query
/// is reported once the connection is settled — the UI keeps the rows that came before the cancel —
/// and what the UI is left with, a reopened connection or none, goes into `connection`.
async fn reconnect_after_cancel(
    connection: &mut Option<Connection>,
    dropped: Connection,
    query_id: u64,
    connect_timeout: Duration,
    events: &Sender<Event>,
    notify: &dyn Fn(),
) -> bool {
    // Dropping the client of the cancelled connection, and with it its socket, is what stops the
    // query on the server; its settings and last known database are what the new one opens with.
    let Connection {
        config, context, ..
    } = dropped;
    let database = context.as_ref().map(|key| key.database.clone());
    let reopened = timeout(connect_timeout, connect(&config))
        .await
        .ok()
        .and_then(Result::ok)
        .map(|(client, _)| Connection {
            client,
            config,
            context,
        });

    if !send(
        events,
        notify,
        Event::QueryFailed {
            query_id,
            message: CANCELLED.to_owned(),
        },
    ) {
        return false;
    }
    let Some(mut reopened) = reopened else {
        return send(events, notify, Event::Disconnected);
    };
    if let Some(database) = database {
        // A database the reopened connection cannot open is no failure of its own: the context
        // query below names the one it did land in, and the UI follows that.
        let _ = use_database(&mut reopened, &database).await;
    }
    let kept = report_context(&mut reopened, events, notify).await;
    *connection = Some(reopened);
    kept
}

/// Re-reads the database of the connection and tells the UI when it moved; false means the UI
/// dropped its receiver. A context query that fails says nothing: the database the server last
/// named is still the one the queries ran in.
async fn report_context(
    connection: &mut Connection,
    events: &Sender<Event>,
    notify: &dyn Fn(),
) -> bool {
    let Ok(key) = context(&mut connection.client).await else {
        return true;
    };
    if connection.context.as_ref() == Some(&key) {
        return true;
    }
    connection.context = Some(key.clone());
    send(events, notify, Event::ContextChanged(key))
}

/// The server and database this connection runs in, as the server names them.
async fn context(client: &mut Client<Compat<TcpStream>>) -> Result<DbKey, String> {
    let Some(row) = client
        .simple_query(CONTEXT_QUERY)
        .await
        .map_err(|error| error.to_string())?
        .into_row()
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

/// Opens a connection with these settings and reads the server's version line from it.
async fn connect(cfg: &ConnConfig) -> Result<(Client<Compat<TcpStream>>, String), ConnectError> {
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

/// How an `Execute` ended, and what that means for the connection it ran on.
enum Ended {
    /// Its result is reported and the connection is still there.
    Reported,
    /// The UI cancelled it: the stream and the client are gone, so the connection has to reopen.
    Cancelled,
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

/// Runs every batch of one script on an open connection, streaming its result sets as they arrive.
/// While `guarded`, the batches run inside the backstop transaction, which is closed again before
/// the query is reported, so a write the gate missed is undone whatever the UI is told about it; the
/// single-use override runs the same script with `guarded` off. A set cancel flag ends the query and
/// costs the connection.
async fn execute(
    connection: &mut Connection,
    query_id: u64,
    sql: String,
    guarded: bool,
    cancel: &AtomicBool,
    events: &Sender<Event>,
    notify: &dyn Fn(),
) -> Ended {
    let started = Instant::now();
    let mut set_index = 0;
    let mut total_rows = 0;
    let mut failed: Option<String> = None;
    let mut cancelled = false;

    if guarded && let Err(error) = drain(&mut connection.client, BEGIN_TRANSACTION).await {
        failed = Some(error.to_string());
    }

    if failed.is_none() {
        for batch in split_batches(&sql) {
            match run_batch(
                &mut connection.client,
                &batch,
                query_id,
                &mut set_index,
                cancel,
                events,
                notify,
            )
            .await
            {
                Ok(rows) => total_rows += rows,
                Err(QueryError::Abandoned) => return Ended::Gone,
                Err(QueryError::Cancelled) => {
                    cancelled = true;
                    break;
                }
                Err(e) => {
                    failed = Some(e.to_string());
                    break;
                }
            }
        }
    }

    // Also after a batch that failed with the transaction still open, and after a batch that never
    // ran because opening it failed. A rollback that itself failed says the session may still hold
    // an open transaction, so it is told whatever else already went wrong. A cancelled query is not
    // asked to roll back: its connection is already on its way out.
    if !cancelled
        && guarded
        && let Err(error) = drain(&mut connection.client, ROLLBACK_TRANSACTION).await
    {
        failed = Some(match failed {
            Some(message) => format!("{message}; the rollback failed too: {error}"),
            None => error.to_string(),
        });
    }

    if cancelled {
        return Ended::Cancelled;
    }
    let ended = match failed {
        Some(message) => Event::QueryFailed { query_id, message },
        None => Event::QueryDone {
            query_id,
            elapsed: started.elapsed(),
            total_rows,
        },
    };
    if send(events, notify, ended) {
        Ended::Reported
    } else {
        Ended::Gone
    }
}

/// Runs a batch whose result the UI never sees, reading its stream to the end so the next query can
/// be sent on the same connection.
async fn drain(
    client: &mut Client<Compat<TcpStream>>,
    batch: &str,
) -> Result<(), tiberius::error::Error> {
    let mut stream = client.simple_query(batch).await?;
    while stream.try_next().await?.is_some() {}
    Ok(())
}

/// Streams one batch to the UI: what the server announces opens a set, its rows go out in chunks,
/// and a set ends with its batch — the last chunk goes out even when the batch fails, and even when
/// a cancel interrupts it. `set_index` numbers the sets across all batches; the result is the number
/// of rows the batch read.
async fn run_batch(
    client: &mut Client<Compat<TcpStream>>,
    batch: &str,
    query_id: u64,
    set_index: &mut usize,
    cancel: &AtomicBool,
    events: &Sender<Event>,
    notify: &dyn Fn(),
) -> Result<u64, QueryError> {
    let mut stream = wait_for(client.simple_query(batch), cancel).await?;
    let mut open: Option<(usize, Batcher)> = None;
    let mut rows = 0;

    let emit = |event| {
        if send(events, notify, event) {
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
    let streamed: Result<u64, QueryError> = async {
        while let Some(item) = wait_for(stream.try_next(), cancel).await? {
            match item {
                QueryItem::Metadata(meta) => {
                    flush(&mut open)?;
                    let columns = columns_of(meta.columns());
                    emit(Event::ResultStarted {
                        query_id,
                        set_index: *set_index,
                        columns: columns.clone(),
                    })?;
                    open = Some((*set_index, Batcher::new(columns, CHUNK_ROWS, CHUNK_AGE)));
                    *set_index += 1;
                }
                QueryItem::Row(row) => {
                    // The server always announces a set before its rows, so a row without one is a
                    // protocol break the driver reports as an error of its own.
                    let Some((index, batcher)) = open.as_mut() else {
                        continue;
                    };
                    for (_, data) in row.cells() {
                        batcher.current().push_cell(|text| write_cell(data, text))?;
                    }
                    rows += 1;
                    if let Some(chunk) = batcher.row_done(Instant::now()) {
                        emit(Event::Rows {
                            query_id,
                            set_index: *index,
                            rows: chunk,
                        })?;
                    }
                }
            }
        }
        Ok(rows)
    }
    .await;

    // A set ends with its batch: its last chunk goes out now, not when a later batch reports.
    flush(&mut open)?;
    streamed
}

/// The columns of a result set as the UI sees them.
fn columns_of(columns: &[Column]) -> Vec<ColumnMeta> {
    columns
        .iter()
        .map(|column| ColumnMeta {
            name: column.name().to_owned(),
            type_name: format!("{:?}", column.column_type()),
        })
        .collect()
}

/// Sends one event, then wakes the UI; false when the UI dropped its receiver.
fn send(events: &Sender<Event>, notify: &dyn Fn(), event: Event) -> bool {
    if events.send(event).is_err() {
        return false;
    }
    notify();
    true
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

    // A plan request waits for an answer under the query_id it sent: an answer of another kind, or
    // under another id, leaves the plan pane empty while the query it belongs to is still running.
    #[test]
    fn explain_answers_its_own_query_while_plans_are_not_implemented() {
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
        assert!(matches!(event, Event::QueryFailed { query_id: 9, message }
                if message == "not implemented"));
    }

    // The definition pane matches the answer to the request_id it sent: without one it waits for a
    // request that can never be answered, and the pane stays empty without a word about why.
    #[test]
    fn definition_answers_its_own_request_while_definitions_are_not_implemented() {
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
                if message == "not implemented")
        );
    }

    // notify fires once per event: zero leaves the window unpainted, twice repaints it every frame.
    // A command that answers nothing (LoadCatalog) fires no notify and must not end the thread: the
    // Disconnect behind it would never be answered.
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
        assert_eq!(events.len(), 2);
        assert!(matches!(events[0], Event::QueryFailed { query_id: 1, .. }));
        assert!(matches!(events[1], Event::Disconnected));
        assert_eq!(notified.load(Ordering::Relaxed), 2);
    }

    // A server that takes the socket and never answers has to end in "connect timeout": without the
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
            matches!(event, Event::ConnectFailed { message } if message == "connect timeout"),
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
}
