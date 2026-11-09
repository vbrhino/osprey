//! The DB thread: connecting, running batches, streaming rows.

use std::sync::mpsc::{Receiver, Sender};
use std::time::Duration;

use tiberius::{Client, Row};
use tokio::net::TcpStream;
use tokio_util::compat::{Compat, TokioAsyncWriteCompatExt};

use crate::conn::config::ConnConfig;
use crate::db::protocol::{Command, Event};

/// How long one connect attempt may take before the UI is told it timed out.
const CONNECT_TIMEOUT: Duration = Duration::from_secs(10);

/// The channels to the DB thread; the thread ends when `commands` or `events` is dropped.
pub struct WorkerHandle {
    /// Send requests to the DB thread here.
    pub commands: Sender<Command>,
    /// Read what happened on the DB thread from here.
    pub events: Receiver<Event>,
}

/// Starts the DB thread. `notify` is called after every event sent (UI passes ctx.request_repaint).
pub fn spawn(notify: impl Fn() + Send + 'static) -> WorkerHandle {
    let (commands, cmd_rx) = std::sync::mpsc::channel();
    let (evt_tx, events) = std::sync::mpsc::channel();
    std::thread::spawn(move || run(cmd_rx, evt_tx, notify));
    WorkerHandle { commands, events }
}

/// Why a connect attempt failed; the message is what the UI shows the user.
#[derive(Debug, thiserror::Error)]
enum ConnectError {
    #[error("{0}")]
    Io(#[from] std::io::Error),
    #[error(transparent)]
    Driver(#[from] tiberius::error::Error),
    #[error("SELECT @@VERSION returned no version")]
    NoVersion,
}

/// Owns the connection until the UI goes away, handling one command at a time.
fn run(cmd_rx: Receiver<Command>, evt_tx: Sender<Event>, notify: impl Fn() + Send + 'static) {
    let runtime = match tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
    {
        Ok(runtime) => runtime,
        Err(e) => {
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

    let mut client = None;
    while let Ok(cmd) = cmd_rx.recv() {
        if !runtime.block_on(handle(cmd, &mut client, &evt_tx, &notify)) {
            break;
        }
    }
}

/// Handles one command; false means the UI dropped its receiver and the thread should end.
async fn handle(
    cmd: Command,
    client: &mut Option<Client<Compat<TcpStream>>>,
    events: &Sender<Event>,
    notify: &dyn Fn(),
) -> bool {
    match cmd {
        Command::Connect(cfg) => match tokio::time::timeout(CONNECT_TIMEOUT, connect(&cfg)).await {
            Ok(Ok((connected, server))) => {
                *client = Some(connected);
                send(events, notify, Event::Connected { server })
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
        },
        Command::Execute { query_id, sql } => match client.as_mut() {
            Some(client) => execute(client, query_id, sql, events, notify).await,
            None => send(
                events,
                notify,
                Event::QueryFailed {
                    query_id,
                    message: "not connected".to_owned(),
                },
            ),
        },
        Command::Disconnect => {
            *client = None;
            send(events, notify, Event::Disconnected)
        }
        Command::Shutdown => false,
    }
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
    Ok((client, version_line(&row)))
}

/// The first line of `@@VERSION`: the version, without the build and copyright lines below it.
fn version_line(row: &Row) -> String {
    row.get::<&str, _>(0)
        .unwrap_or_default()
        .lines()
        .next()
        .unwrap_or_default()
        .to_owned()
}

/// Runs one script on an open connection; false means the UI dropped its receiver. M-08 fills this in.
async fn execute(
    _client: &mut Client<Compat<TcpStream>>,
    query_id: u64,
    _sql: String,
    events: &Sender<Event>,
    notify: &dyn Fn(),
) -> bool {
    send(
        events,
        notify,
        Event::QueryFailed {
            query_id,
            message: "execute: not implemented".to_owned(),
        },
    )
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
    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::mpsc::RecvTimeoutError;

    /// How long the DB thread may take to answer a command that needs no server.
    const ANSWER_WITHIN: Duration = Duration::from_secs(5);

    fn config_to_a_closed_port() -> ConnConfig {
        ConnConfig {
            host: "127.0.0.1".to_owned(),
            port: 1,
            user: "sa".to_owned(),
            password: "pw".to_owned(),
            ..ConnConfig::default()
        }
    }

    // A refused TCP connection has to reach the UI as ConnectFailed: a worker that swallows it
    // leaves the window waiting for a Connected that never comes.
    #[test]
    fn connect_to_a_closed_port_reports_connect_failed() {
        let worker = spawn(|| {});
        worker
            .commands
            .send(Command::Connect(config_to_a_closed_port()))
            .unwrap();

        let event = worker.events.recv_timeout(ANSWER_WITHIN).unwrap();
        assert!(matches!(event, Event::ConnectFailed { .. }));
    }

    // An Execute before any Connect has to answer under the query_id it was given: the UI drops
    // every event whose id is not the current query's, so a wrong id means no feedback at all.
    #[test]
    fn execute_without_a_connection_answers_its_own_query() {
        let worker = spawn(|| {});
        worker
            .commands
            .send(Command::Execute {
                query_id: 7,
                sql: "SELECT 1".to_owned(),
            })
            .unwrap();

        let event = worker.events.recv_timeout(ANSWER_WITHIN).unwrap();
        assert!(
            matches!(event, Event::QueryFailed { query_id: 7, message } if message == "not connected")
        );
    }

    // notify has to fire exactly once per event: zero leaves the window unpainted until something
    // else repaints it, twice repaints the same event every frame.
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
            },
            Command::Disconnect,
        ] {
            worker.commands.send(cmd).unwrap();
        }
        worker.commands.send(Command::Shutdown).unwrap();
        drop(worker.commands);

        let mut events = 0;
        while worker.events.recv().is_ok() {
            events += 1;
        }
        assert_eq!(events, 2);
        assert_eq!(notified.load(Ordering::Relaxed), 2);
    }

    // Shutdown has to leave the loop: a thread that keeps waiting on the channel keeps its
    // connection open and outlives the window that asked for it.
    #[test]
    fn shutdown_ends_the_thread() {
        let worker = spawn(|| {});
        worker.commands.send(Command::Shutdown).unwrap();

        assert!(matches!(
            worker.events.recv_timeout(ANSWER_WITHIN),
            Err(RecvTimeoutError::Disconnected)
        ));
    }

    // Closing the window without sending Shutdown drops the sender; recv() then fails and the
    // thread has to notice instead of looping on a channel nobody writes to.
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
